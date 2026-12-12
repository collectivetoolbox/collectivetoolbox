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

//! Generated native Rust WebAssembly substitute descriptors `85899_88792`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteModuleMeta, SubstituteVm, WasmLinearMemory,
    WasmSubstituteDescriptor, WasmSubstituteHost, WasmSubstituteInstance,
    WasmTable, WasmTrap, ops,
};

pub mod desc_0 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize];
const FN_0_CALLEES: &[usize] = &[91usize];
const FN_1_CALLEES: &[usize] = &[0usize, 91usize];
const FN_2_CALLEES: &[usize] = &[0usize, 91usize];
const FN_3_CALLEES: &[usize] = &[0usize, 1usize, 91usize];
const FN_4_CALLEES: &[usize] = &[0usize, 2usize, 91usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 4usize, 91usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 10usize, 91usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 11usize, 91usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 0usize, 91usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 12usize, 91usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 6usize, 1usize, 91usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 110usize, 3usize, 91usize];
const FN_12_CALLEES: &[usize] = &[0usize, 111usize];
const FN_13_CALLEES: &[usize] = &[0usize, 111usize];
const FN_14_CALLEES: &[usize] = &[0usize, 7usize, 8usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize, 92usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize, 92usize];
const FN_18_CALLEES: &[usize] = &[0usize, 0usize, 8usize, 91usize];
const FN_19_CALLEES: &[usize] = &[0usize, 1usize, 8usize, 91usize];
const FN_20_CALLEES: &[usize] = &[0usize, 2usize, 0usize, 3usize, 4usize, 1usize, 5usize, 91usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 6usize, 0usize, 91usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 7usize, 1usize, 5usize, 0usize, 9usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 111usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 91usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 91usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 91usize];
const FN_29_CALLEES: &[usize] = &[0usize, 2usize, 91usize];
const FN_30_CALLEES: &[usize] = &[0usize, 5usize, 91usize];
const FN_31_CALLEES: &[usize] = &[0usize, 7usize, 91usize];
const FN_32_CALLEES: &[usize] = &[0usize, 2usize, 91usize];
const FN_33_CALLEES: &[usize] = &[0usize, 112usize, 113usize, 1usize, 114usize, 0usize, 5usize, 91usize];
const FN_34_CALLEES: &[usize] = &[0usize, 112usize, 113usize, 0usize, 114usize, 1usize, 5usize, 91usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 115usize, 91usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 115usize, 91usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 116usize, 112usize, 19usize, 114usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 116usize, 112usize, 20usize, 114usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 7usize, 13usize, 117usize];
const FN_40_CALLEES: &[usize] = &[0usize, 7usize, 14usize, 117usize];
const FN_41_CALLEES: &[usize] = &[0usize, 15usize, 117usize];
const FN_42_CALLEES: &[usize] = &[0usize, 113usize, 0usize, 2usize, 114usize];
const FN_43_CALLEES: &[usize] = &[0usize, 113usize, 1usize, 5usize, 91usize, 114usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 111usize, 91usize, 2usize, 4usize, 8usize, 9usize, 110usize, 93usize, 2usize, 7usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 118usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 91usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 91usize];
const FN_47_CALLEES: &[usize] = &[0usize, 13usize, 92usize];
const FN_48_CALLEES: &[usize] = &[0usize, 14usize, 92usize];
const FN_49_CALLEES: &[usize] = &[0usize, 15usize, 92usize];
const FN_50_CALLEES: &[usize] = &[0usize, 27usize, 92usize];
const FN_51_CALLEES: &[usize] = &[0usize, 28usize, 92usize];
const FN_52_CALLEES: &[usize] = &[0usize, 28usize, 92usize];
const FN_53_CALLEES: &[usize] = &[0usize, 28usize, 92usize];
const FN_54_CALLEES: &[usize] = &[0usize, 21usize, 92usize];
const FN_55_CALLEES: &[usize] = &[0usize, 22usize, 92usize];
const FN_56_CALLEES: &[usize] = &[0usize, 91usize];
const FN_57_CALLEES: &[usize] = &[0usize, 91usize];
const FN_58_CALLEES: &[usize] = &[0usize, 0usize];
const FN_59_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 91usize];
const FN_60_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 91usize];
const FN_61_CALLEES: &[usize] = &[0usize, 1usize, 91usize];
const FN_62_CALLEES: &[usize] = &[0usize, 14usize];
const FN_63_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 5usize];
const FN_64_GLOBALS: &[usize] = &[15usize];
const FN_64_CALLEES: &[usize] = &[0usize, 18usize, 10usize, 10usize];
const FN_65_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 5usize];
const FN_66_GLOBALS: &[usize] = &[15usize];
const FN_66_CALLEES: &[usize] = &[0usize, 20usize, 10usize, 10usize];
const FN_67_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 13usize, 9usize, 114usize, 119usize, 117usize, 120usize, 1usize, 4usize];
const FN_68_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 11usize, 13usize, 121usize, 0usize, 122usize, 113usize, 114usize, 2usize, 117usize, 13usize, 9usize, 119usize, 120usize, 20usize, 94usize, 123usize];
const FN_69_CALLEES: &[usize] = &[0usize, 0usize, 9usize, 0usize, 95usize];
const FN_70_CALLEES: &[usize] = &[0usize, 0usize, 4usize, 9usize, 0usize, 95usize];
const FN_71_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 2usize, 91usize, 22usize, 124usize, 2usize, 4usize, 125usize, 126usize, 127usize, 128usize, 96usize, 1usize, 10usize, 0usize, 8usize, 19usize, 17usize, 112usize, 121usize, 117usize, 2usize, 12usize, 1usize, 5usize];
const FN_72_CALLEES: &[usize] = &[0usize, 4usize, 0usize, 16usize, 8usize, 0usize, 92usize, 91usize, 14usize, 95usize];
const FN_73_CALLEES: &[usize] = &[0usize, 19usize, 112usize, 14usize, 91usize];
const FN_74_CALLEES: &[usize] = &[0usize, 25usize, 14usize, 91usize];
const FN_75_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 16usize, 14usize, 14usize, 8usize, 22usize, 96usize, 16usize, 19usize, 112usize, 4usize, 20usize, 95usize];
const FN_76_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 16usize, 14usize, 14usize, 19usize, 112usize, 95usize];
const FN_77_GLOBALS: &[usize] = &[8usize];
const FN_77_CALLEES: &[usize] = &[0usize, 111usize, 14usize, 15usize, 91usize, 16usize, 14usize, 17usize, 2usize, 10usize, 117usize, 15usize, 20usize, 5usize, 10usize, 10usize, 23usize, 95usize];
const FN_78_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_79_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_80_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 8usize, 3usize, 16usize, 14usize, 14usize, 2usize, 16usize, 5usize, 22usize, 128usize, 96usize, 117usize, 126usize, 123usize, 122usize, 10usize, 4usize, 95usize];
const FN_81_CALLEES: &[usize] = &[0usize, 19usize, 112usize];
const FN_82_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 8usize];
const FN_83_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 28usize, 0usize];
const FN_84_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 2usize, 91usize, 24usize, 19usize, 112usize, 4usize];
const FN_85_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 24usize, 19usize, 129usize, 91usize, 9usize, 4usize, 8usize, 112usize, 95usize, 7usize, 10usize, 11usize, 13usize];
const FN_86_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 10usize, 2usize, 91usize, 24usize, 19usize, 129usize, 16usize, 8usize, 112usize, 95usize, 9usize, 14usize];
const FN_87_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 10usize, 91usize, 24usize, 19usize, 129usize, 20usize, 92usize, 21usize, 112usize, 9usize, 8usize, 5usize, 4usize, 95usize, 113usize, 130usize, 114usize, 94usize, 13usize];
const FN_88_GLOBALS: &[usize] = &[8usize];
const FN_88_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 92usize, 91usize, 19usize, 2usize, 0usize, 17usize];
const FN_89_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 24usize, 19usize, 129usize, 91usize, 4usize, 5usize, 92usize, 29usize, 7usize, 9usize, 8usize, 112usize, 5usize, 4usize, 95usize, 10usize, 113usize, 130usize, 114usize, 94usize, 123usize, 128usize, 122usize, 13usize, 126usize];
const FN_90_CALLEES: &[usize] = &[0usize, 91usize];
const FN_91_CALLEES: &[usize] = &[0usize, 91usize];
const FN_92_CALLEES: &[usize] = &[0usize, 0usize];
const FN_93_CALLEES: &[usize] = &[0usize, 3usize, 11usize];
const FN_94_CALLEES: &[usize] = &[0usize, 4usize, 11usize, 91usize];
const FN_95_CALLEES: &[usize] = &[0usize, 6usize, 3usize];
const FN_96_CALLEES: &[usize] = &[0usize, 91usize];
const FN_97_CALLEES: &[usize] = &[0usize, 1usize, 91usize];
const FN_98_CALLEES: &[usize] = &[0usize, 2usize, 91usize];
const FN_99_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_99_CALLEES: &[usize] = &[0usize, 3usize, 6usize, 30usize, 91usize];
const FN_100_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_100_CALLEES: &[usize] = &[0usize, 32usize, 91usize, 31usize];
const FN_101_GLOBALS: &[usize] = &[1usize];
const FN_101_CALLEES: &[usize] = &[0usize, 3usize, 11usize, 4usize, 91usize];
const FN_102_GLOBALS: &[usize] = &[1usize];
const FN_102_CALLEES: &[usize] = &[0usize, 38usize, 92usize, 91usize, 6usize, 12usize, 18usize];
const FN_103_GLOBALS: &[usize] = &[1usize];
const FN_103_CALLEES: &[usize] = &[0usize, 4usize, 91usize];
const FN_104_GLOBALS: &[usize] = &[1usize];
const FN_104_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 10usize, 91usize];
const FN_105_GLOBALS: &[usize] = &[1usize];
const FN_105_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 11usize, 91usize];
const FN_106_CALLEES: &[usize] = &[0usize, 131usize];
const FN_107_CALLEES: &[usize] = &[0usize, 131usize];
const FN_108_CALLEES: &[usize] = &[0usize, 3usize, 13usize, 11usize, 8usize];
const FN_109_CALLEES: &[usize] = &[0usize, 42usize, 92usize];
const FN_110_CALLEES: &[usize] = &[0usize, 42usize];
const FN_111_CALLEES: &[usize] = &[0usize, 42usize, 92usize];
const FN_112_CALLEES: &[usize] = &[0usize, 31usize, 6usize, 30usize];
const FN_113_CALLEES: &[usize] = &[0usize, 31usize, 7usize, 30usize];
const FN_114_CALLEES: &[usize] = &[0usize, 31usize, 8usize, 30usize];
const FN_115_GLOBALS: &[usize] = &[16usize];
const FN_115_CALLEES: &[usize] = &[0usize, 47usize];
const FN_116_GLOBALS: &[usize] = &[8usize];
const FN_116_CALLEES: &[usize] = &[0usize, 32usize, 31usize, 7usize];
const FN_117_GLOBALS: &[usize] = &[19usize, 16usize, 1usize];
const FN_117_CALLEES: &[usize] = &[0usize, 131usize, 91usize, 43usize];
const FN_118_CALLEES: &[usize] = &[0usize, 46usize, 3usize, 11usize, 12usize, 6usize];
const FN_119_CALLEES: &[usize] = &[0usize, 47usize, 3usize, 11usize, 12usize, 6usize];
const FN_120_GLOBALS: &[usize] = &[16usize];
const FN_120_CALLEES: &[usize] = &[0usize, 131usize, 44usize, 11usize, 92usize, 8usize, 32usize, 132usize, 0usize, 3usize];
const FN_121_GLOBALS: &[usize] = &[16usize, 19usize, 18usize];
const FN_121_CALLEES: &[usize] = &[0usize, 131usize, 92usize];
const FN_122_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_122_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 91usize];
const FN_123_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_123_CALLEES: &[usize] = &[0usize, 50usize, 47usize, 91usize];
const FN_124_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_124_CALLEES: &[usize] = &[0usize, 51usize, 48usize, 91usize];
const FN_125_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize, 1usize];
const FN_125_CALLEES: &[usize] = &[0usize, 131usize, 91usize, 44usize, 26usize, 30usize, 32usize, 132usize, 43usize];
const FN_126_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize];
const FN_126_CALLEES: &[usize] = &[0usize, 131usize, 91usize, 44usize, 26usize, 30usize, 32usize, 43usize];
const FN_127_CALLEES: &[usize] = &[0usize, 57usize, 92usize, 32usize, 91usize, 46usize, 47usize];
const FN_128_CALLEES: &[usize] = &[0usize, 2usize, 91usize];
const FN_129_CALLEES: &[usize] = &[0usize, 5usize, 91usize];
const FN_130_CALLEES: &[usize] = &[0usize, 7usize, 91usize];
const FN_131_CALLEES: &[usize] = &[0usize, 2usize, 91usize];
const FN_132_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_132_CALLEES: &[usize] = &[0usize, 115usize, 91usize, 31usize, 19usize, 30usize];
const FN_133_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_133_CALLEES: &[usize] = &[0usize, 115usize, 91usize, 112usize, 3usize, 113usize, 0usize, 114usize, 1usize, 5usize, 2usize, 4usize];
const FN_134_CALLEES: &[usize] = &[0usize, 31usize, 9usize];
const FN_135_CALLEES: &[usize] = &[0usize, 31usize, 10usize];
const FN_136_CALLEES: &[usize] = &[0usize, 31usize, 11usize];
const FN_137_GLOBALS: &[usize] = &[19usize];
const FN_137_CALLEES: &[usize] = &[0usize, 131usize];
const FN_138_CALLEES: &[usize] = &[0usize, 45usize, 92usize];
const FN_139_CALLEES: &[usize] = &[0usize, 53usize, 92usize];
const FN_140_CALLEES: &[usize] = &[0usize, 54usize, 92usize];
const FN_141_CALLEES: &[usize] = &[0usize, 55usize, 92usize];
const FN_142_CALLEES: &[usize] = &[0usize, 56usize, 92usize];
const FN_143_CALLEES: &[usize] = &[0usize, 52usize, 92usize, 57usize];
const FN_144_CALLEES: &[usize] = &[0usize, 57usize, 92usize];
const FN_145_CALLEES: &[usize] = &[0usize, 58usize, 92usize];
const FN_146_CALLEES: &[usize] = &[0usize, 62usize, 92usize];
const FN_147_CALLEES: &[usize] = &[0usize, 63usize, 92usize];
const FN_148_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 10usize, 25usize, 112usize, 4usize, 0usize];
const FN_149_GLOBALS: &[usize] = &[21usize];
const FN_149_CALLEES: &[usize] = &[0usize, 52usize, 4usize, 4usize, 91usize];
const FN_150_CALLEES: &[usize] = &[0usize, 4usize, 4usize];
const FN_151_GLOBALS: &[usize] = &[21usize];
const FN_151_CALLEES: &[usize] = &[0usize, 4usize, 2usize, 10usize, 0usize, 112usize, 91usize];
const FN_152_GLOBALS: &[usize] = &[21usize];
const FN_152_CALLEES: &[usize] = &[0usize, 112usize, 91usize];
const FN_153_CALLEES: &[usize] = &[0usize, 96usize, 54usize];
const FN_154_CALLEES: &[usize] = &[0usize, 2usize, 10usize, 0usize, 91usize, 73usize];
const FN_155_CALLEES: &[usize] = &[0usize, 44usize, 56usize, 32usize, 73usize];
const FN_156_CALLEES: &[usize] = &[0usize, 11usize, 4usize, 1usize, 5usize, 73usize, 1usize];
const FN_157_CALLEES: &[usize] = &[0usize, 6usize, 6usize];
const FN_158_GLOBALS: &[usize] = &[8usize];
const FN_158_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 91usize, 25usize, 1usize, 1usize, 5usize, 0usize];
const FN_159_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_159_CALLEES: &[usize] = &[0usize, 91usize, 59usize];
const FN_160_GLOBALS: &[usize] = &[16usize, 1usize, 19usize];
const FN_160_CALLEES: &[usize] = &[0usize, 59usize, 92usize, 91usize, 0usize, 111usize, 36usize, 45usize];
const FN_161_GLOBALS: &[usize] = &[1usize];
const FN_161_CALLEES: &[usize] = &[0usize, 60usize, 92usize, 91usize, 2usize];
const FN_162_GLOBALS: &[usize] = &[1usize];
const FN_162_CALLEES: &[usize] = &[0usize, 60usize, 92usize, 91usize, 3usize];
const FN_163_GLOBALS: &[usize] = &[1usize];
const FN_163_CALLEES: &[usize] = &[0usize, 60usize, 92usize, 91usize, 4usize];
const FN_164_GLOBALS: &[usize] = &[1usize];
const FN_164_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 91usize, 38usize];
const FN_165_GLOBALS: &[usize] = &[1usize];
const FN_165_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 91usize, 39usize];
const FN_166_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 4usize, 17usize, 2usize, 5usize, 8usize, 23usize, 1usize, 1usize, 2usize, 10usize, 1usize, 0usize, 7usize, 15usize, 95usize, 73usize];
const FN_167_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 10usize, 10usize, 25usize, 113usize, 130usize];
const FN_168_CALLEES: &[usize] = &[0usize, 132usize, 75usize, 97usize];
const FN_169_CALLEES: &[usize] = &[0usize, 133usize];
const FN_170_CALLEES: &[usize] = &[0usize, 133usize];
const FN_171_CALLEES: &[usize] = &[0usize, 76usize, 136usize];
const FN_172_CALLEES: &[usize] = &[0usize, 76usize, 137usize];
const FN_173_CALLEES: &[usize] = &[0usize, 76usize, 138usize];
const FN_174_CALLEES: &[usize] = &[0usize, 76usize, 110usize];
const FN_175_GLOBALS: &[usize] = &[21usize];
const FN_175_CALLEES: &[usize] = &[0usize, 53usize, 92usize, 91usize];
const FN_176_CALLEES: &[usize] = &[0usize, 91usize];
const FN_177_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 4usize, 17usize, 8usize, 25usize, 1usize, 2usize, 10usize, 15usize, 0usize, 7usize, 95usize];
const FN_178_CALLEES: &[usize] = &[0usize, 4usize, 17usize, 8usize, 25usize, 1usize, 4usize, 9usize, 10usize, 10usize, 15usize, 95usize, 52usize];
const FN_179_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 91usize, 4usize, 26usize, 8usize, 25usize, 1usize, 23usize, 3usize, 2usize, 10usize, 1usize, 0usize, 95usize, 52usize];
const FN_180_GLOBALS: &[usize] = &[21usize];
const FN_180_CALLEES: &[usize] = &[0usize, 134usize, 83usize, 73usize, 75usize, 139usize, 138usize, 84usize];
const FN_181_CALLEES: &[usize] = &[0usize, 67usize, 86usize];
const FN_182_CALLEES: &[usize] = &[0usize, 132usize, 85usize, 73usize];
const FN_183_CALLEES: &[usize] = &[0usize, 4usize, 23usize, 129usize, 10usize, 10usize, 25usize, 130usize, 113usize];
const FN_184_CALLEES: &[usize] = &[0usize, 75usize, 136usize, 91usize, 139usize, 4usize, 4usize, 25usize, 1usize, 26usize, 10usize, 10usize, 1usize, 5usize, 8usize, 10usize, 1usize, 9usize, 95usize, 52usize, 4usize, 98usize, 114usize, 3usize, 0usize, 2usize, 140usize, 116usize, 5usize, 23usize, 141usize, 142usize, 89usize, 8usize, 9usize];
const FN_185_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_185_CALLEES: &[usize] = &[0usize, 53usize, 91usize, 90usize, 132usize, 73usize];
const FN_186_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_186_CALLEES: &[usize] = &[0usize, 53usize, 91usize, 90usize, 73usize];
const FN_187_CALLEES: &[usize] = &[0usize, 92usize, 92usize, 68usize, 86usize, 91usize];
const FN_188_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 90usize, 73usize];
const FN_189_CALLEES: &[usize] = &[0usize];
const FN_190_CALLEES: &[usize] = &[0usize];
const FN_191_CALLEES: &[usize] = &[0usize];
const FN_192_CALLEES: &[usize] = &[0usize];
const FN_193_CALLEES: &[usize] = &[0usize, 53usize, 92usize];
const FN_194_CALLEES: &[usize] = &[0usize, 91usize, 92usize];
const FN_195_CALLEES: &[usize] = &[0usize, 92usize, 92usize];
const FN_196_CALLEES: &[usize] = &[0usize, 92usize, 92usize];
const FN_197_CALLEES: &[usize] = &[0usize, 93usize, 92usize];
const FN_198_CALLEES: &[usize] = &[0usize, 24usize, 92usize, 88usize, 23usize];
const FN_199_CALLEES: &[usize] = &[0usize, 2usize];
const FN_200_CALLEES: &[usize] = &[0usize, 2usize];
const FN_201_CALLEES: &[usize] = &[0usize, 0usize, 91usize];
const FN_202_CALLEES: &[usize] = &[0usize, 1usize, 91usize];
const FN_203_CALLEES: &[usize] = &[0usize, 91usize];
const FN_204_CALLEES: &[usize] = &[0usize, 91usize];
const FN_205_CALLEES: &[usize] = &[0usize, 91usize];
const FN_206_CALLEES: &[usize] = &[0usize, 0usize, 91usize, 1usize, 0usize];
const FN_207_CALLEES: &[usize] = &[0usize, 91usize, 1usize];
const FN_208_CALLEES: &[usize] = &[0usize, 14usize, 14usize];
const FN_209_CALLEES: &[usize] = &[0usize, 15usize, 14usize];
const FN_210_CALLEES: &[usize] = &[0usize, 1usize];
const FN_211_CALLEES: &[usize] = &[0usize, 25usize, 16usize];
const FN_212_CALLEES: &[usize] = &[0usize, 38usize, 16usize];
const FN_213_CALLEES: &[usize] = &[0usize, 26usize, 16usize];
const FN_214_CALLEES: &[usize] = &[0usize, 4usize, 6usize];
const FN_215_CALLEES: &[usize] = &[0usize, 2usize, 16usize];
const FN_216_CALLEES: &[usize] = &[0usize, 1usize, 16usize];
const FN_217_CALLEES: &[usize] = &[0usize, 4usize, 91usize, 9usize, 10usize, 9usize, 11usize, 143usize, 13usize, 8usize, 5usize, 10usize, 27usize, 95usize];
const FN_218_CALLEES: &[usize] = &[0usize, 5usize, 4usize, 0usize, 91usize, 8usize, 144usize];
const FN_219_CALLEES: &[usize] = &[0usize, 9usize, 4usize, 8usize, 10usize, 13usize, 24usize, 2usize, 11usize, 0usize, 4usize, 95usize];
const FN_220_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 4usize, 8usize, 10usize, 14usize, 24usize, 39usize, 16usize, 4usize];
const FN_221_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 129usize, 4usize];
const FN_222_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 91usize];
const FN_223_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 0usize, 91usize, 4usize, 2usize, 92usize];
const FN_224_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 92usize, 4usize, 4usize, 91usize];
const FN_225_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 9usize, 0usize, 91usize, 2usize, 92usize];
const FN_226_CALLEES: &[usize] = &[0usize, 1usize, 5usize, 92usize, 129usize, 29usize, 7usize, 91usize];
const FN_227_CALLEES: &[usize] = &[0usize, 0usize, 4usize, 9usize, 24usize, 21usize, 129usize, 4usize, 1usize, 8usize, 19usize, 112usize, 16usize, 92usize, 4usize, 4usize, 14usize, 5usize, 95usize, 91usize];
const FN_228_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 20usize, 19usize, 112usize, 115usize, 119usize];
const FN_229_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 10usize, 10usize, 14usize];
const FN_230_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 4usize, 20usize, 21usize, 112usize, 71usize, 91usize, 19usize, 0usize, 1usize, 8usize, 11usize, 2usize, 16usize, 92usize, 14usize, 95usize, 10usize];
const FN_231_CALLEES: &[usize] = &[0usize, 91usize, 145usize];
const FN_232_CALLEES: &[usize] = &[0usize, 112usize, 115usize, 119usize];
const FN_233_CALLEES: &[usize] = &[0usize, 115usize, 119usize, 112usize];
const FN_234_CALLEES: &[usize] = &[0usize, 112usize];
const FN_235_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 4usize, 112usize, 91usize, 1usize, 5usize, 92usize, 142usize, 0usize, 1usize, 0usize, 6usize, 4usize, 4usize, 9usize, 75usize, 14usize, 16usize, 14usize, 95usize, 11usize, 8usize, 13usize, 2usize, 10usize, 0usize, 10usize, 10usize, 8usize, 16usize, 2usize, 76usize, 77usize, 78usize, 5usize, 129usize, 71usize];
const FN_236_CALLEES: &[usize] = &[0usize, 0usize, 7usize, 8usize, 14usize, 9usize, 16usize, 92usize, 1usize, 4usize, 8usize, 24usize, 19usize, 112usize, 4usize, 91usize, 14usize, 9usize, 129usize, 15usize, 95usize, 2usize];
const FN_237_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 4usize, 112usize, 5usize, 92usize, 6usize, 14usize, 11usize, 8usize, 13usize, 2usize, 10usize, 0usize, 10usize, 9usize, 8usize, 4usize, 115usize, 119usize];
const FN_238_CALLEES: &[usize] = &[0usize, 0usize, 10usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 10usize];
const FN_239_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 91usize, 24usize, 19usize, 112usize, 4usize, 12usize, 74usize, 0usize, 16usize, 92usize, 8usize, 10usize, 9usize, 14usize, 95usize];
const FN_240_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 16usize, 92usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 7usize, 8usize, 9usize, 14usize, 91usize, 14usize, 95usize, 3usize, 2usize, 8usize, 21usize];
const FN_241_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 16usize, 92usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 7usize, 8usize, 14usize, 9usize, 91usize, 14usize, 5usize, 4usize, 95usize, 71usize, 8usize, 15usize, 16usize];
const FN_242_CALLEES: &[usize] = &[0usize, 146usize, 4usize, 4usize];
const FN_243_CALLEES: &[usize] = &[0usize, 104usize, 5usize, 8usize, 28usize, 146usize, 4usize, 91usize, 14usize];
const FN_244_CALLEES: &[usize] = &[0usize, 7usize, 0usize, 4usize];
const FN_245_CALLEES: &[usize] = &[0usize, 104usize, 5usize, 8usize, 28usize, 146usize, 4usize, 91usize, 14usize];
const FN_246_CALLEES: &[usize] = &[0usize, 5usize, 8usize, 28usize, 125usize, 112usize, 4usize, 91usize, 8usize, 144usize, 14usize];
const FN_247_CALLEES: &[usize] = &[0usize, 125usize, 112usize, 91usize];
const FN_248_CALLEES: &[usize] = &[0usize, 1usize, 125usize, 24usize, 91usize];
const FN_249_CALLEES: &[usize] = &[0usize, 3usize, 112usize, 6usize, 1usize, 24usize, 0usize, 4usize, 2usize, 0usize];
const FN_250_CALLEES: &[usize] = &[0usize, 125usize, 2usize, 1usize, 0usize, 24usize, 4usize, 8usize, 10usize, 4usize, 127usize, 147usize, 148usize, 149usize, 0usize];
const FN_251_CALLEES: &[usize] = &[0usize, 125usize, 3usize, 0usize, 1usize, 0usize, 2usize, 24usize, 0usize, 4usize, 0usize, 8usize, 10usize, 4usize, 1usize, 4usize, 0usize];
const FN_252_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 146usize, 10usize, 91usize, 4usize, 92usize, 112usize, 145usize, 148usize, 150usize, 143usize];
const FN_253_CALLEES: &[usize] = &[0usize, 148usize, 72usize, 147usize, 4usize, 16usize, 125usize, 14usize, 95usize, 91usize, 92usize, 0usize];
const FN_254_CALLEES: &[usize] = &[0usize, 125usize, 4usize, 4usize, 72usize, 24usize, 127usize, 129usize, 7usize, 8usize, 92usize, 4usize];
const FN_255_CALLEES: &[usize] = &[0usize, 4usize, 7usize, 8usize, 24usize, 4usize, 92usize, 4usize];
const FN_256_CALLEES: &[usize] = &[0usize, 125usize, 147usize, 148usize, 149usize, 2usize, 1usize, 1usize, 5usize, 1usize];
const FN_257_CALLEES: &[usize] = &[0usize, 4usize];
const FN_258_CALLEES: &[usize] = &[0usize, 20usize, 91usize, 151usize, 0usize, 11usize, 2usize, 19usize, 125usize, 24usize, 9usize, 95usize];
const FN_259_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 1usize, 5usize, 91usize, 0usize, 4usize];
const FN_260_CALLEES: &[usize] = &[0usize, 4usize, 20usize, 16usize, 8usize, 24usize, 10usize, 145usize, 92usize, 4usize, 17usize, 14usize, 91usize, 72usize, 95usize, 10usize, 112usize, 146usize, 4usize, 1usize, 125usize, 5usize, 0usize, 1usize, 129usize, 28usize, 6usize, 7usize, 152usize, 5usize, 8usize, 144usize, 89usize, 29usize, 30usize, 2usize, 16usize];
const FN_261_CALLEES: &[usize] = &[0usize, 147usize, 148usize];
const FN_262_CALLEES: &[usize] = &[0usize, 147usize, 148usize];
const FN_263_CALLEES: &[usize] = &[0usize, 125usize];
const FN_264_CALLEES: &[usize] = &[0usize, 153usize, 125usize, 4usize, 4usize, 24usize, 81usize, 92usize, 147usize, 148usize];
const FN_265_CALLEES: &[usize] = &[0usize, 125usize, 153usize];
const FN_266_CALLEES: &[usize] = &[0usize, 125usize, 153usize];
const FN_267_CALLEES: &[usize] = &[0usize, 146usize, 4usize, 10usize, 10usize, 24usize, 145usize, 112usize, 125usize, 1usize];
const FN_268_CALLEES: &[usize] = &[0usize, 4usize, 7usize, 8usize, 24usize, 106usize, 92usize, 4usize];
const FN_269_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 146usize, 4usize, 108usize, 92usize, 10usize, 91usize, 4usize, 10usize, 10usize, 145usize, 72usize, 112usize, 117usize, 125usize, 1usize, 129usize];
const FN_270_CALLEES: &[usize] = &[0usize, 112usize, 72usize];
const FN_271_CALLEES: &[usize] = &[0usize, 125usize, 72usize, 116usize, 83usize, 103usize, 24usize, 1usize, 4usize, 16usize, 14usize, 95usize, 91usize, 1usize, 2usize, 147usize, 148usize, 1usize, 154usize, 10usize, 107usize, 112usize, 115usize, 119usize, 82usize, 80usize, 105usize, 0usize, 127usize, 145usize, 129usize, 4usize];
const FN_272_CALLEES: &[usize] = &[0usize, 125usize];
const FN_273_CALLEES: &[usize] = &[0usize, 125usize];
const FN_274_CALLEES: &[usize] = &[0usize, 125usize, 0usize, 0usize, 16usize];
const FN_275_CALLEES: &[usize] = &[0usize, 84usize, 0usize, 0usize, 16usize];
const FN_276_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 6usize, 0usize];
const FN_277_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 84usize, 0usize, 2usize];
const FN_278_CALLEES: &[usize] = &[0usize, 1usize, 6usize];
const FN_279_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_280_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_281_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_282_CALLEES: &[usize] = &[0usize, 148usize, 125usize, 147usize, 92usize];
const FN_283_CALLEES: &[usize] = &[0usize, 116usize, 129usize, 112usize, 74usize, 1usize, 0usize, 3usize, 2usize, 1usize, 0usize, 29usize, 92usize, 0usize, 3usize, 7usize, 2usize, 0usize, 4usize, 10usize, 0usize, 16usize];
const FN_284_CALLEES: &[usize] = &[0usize, 3usize, 125usize, 105usize, 0usize, 148usize, 1usize, 84usize, 2usize, 0usize, 73usize, 6usize, 82usize, 12usize, 0usize, 0usize, 0usize, 16usize, 0usize, 3usize, 1usize];
const FN_285_CALLEES: &[usize] = &[0usize, 3usize, 125usize, 0usize, 112usize, 1usize, 115usize, 119usize, 148usize, 0usize, 73usize, 84usize, 2usize, 6usize, 12usize, 10usize, 1usize, 0usize, 3usize, 0usize];
const FN_286_CALLEES: &[usize] = &[0usize, 112usize, 115usize, 119usize, 1usize, 0usize, 3usize, 125usize, 73usize, 0usize, 6usize, 148usize, 0usize, 114usize, 1usize, 4usize, 0usize, 0usize, 0usize, 84usize, 2usize, 82usize, 12usize, 0usize, 1usize, 0usize, 0usize, 0usize, 16usize, 3usize, 10usize, 11usize, 85usize, 24usize, 1usize];
const FN_287_CALLEES: &[usize] = &[0usize, 3usize, 125usize, 0usize, 73usize, 1usize, 0usize, 6usize, 92usize, 112usize, 0usize, 2usize, 12usize, 0usize, 3usize, 1usize, 24usize, 0usize];
const FN_288_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 145usize, 4usize];
const FN_289_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 145usize, 4usize];
const FN_290_CALLEES: &[usize] = &[0usize, 92usize, 1usize, 153usize, 1usize, 4usize, 1usize, 0usize, 6usize, 12usize, 0usize, 91usize, 154usize, 0usize];
const FN_291_CALLEES: &[usize] = &[0usize, 125usize, 129usize, 3usize, 0usize, 27usize, 16usize, 1usize, 0usize, 0usize, 1usize, 24usize, 1usize, 0usize, 4usize, 0usize, 8usize, 10usize, 4usize, 4usize, 7usize, 6usize, 91usize, 5usize, 2usize, 16usize, 3usize, 14usize, 95usize, 1usize, 0usize, 4usize, 112usize, 145usize, 0usize, 154usize, 1usize, 0usize, 0usize, 0usize, 0usize, 127usize, 7usize, 19usize, 92usize, 1usize, 86usize, 0usize, 6usize, 1usize, 73usize, 12usize, 2usize, 106usize, 10usize, 1usize, 109usize, 3usize, 5usize, 0usize, 1usize, 10usize];
const FN_292_CALLEES: &[usize] = &[0usize, 1usize, 125usize, 1usize, 3usize, 5usize, 0usize, 6usize, 4usize, 16usize, 91usize, 14usize, 10usize, 72usize, 0usize, 95usize];
const FN_293_CALLEES: &[usize] = &[0usize, 16usize, 14usize, 112usize, 1usize, 3usize, 5usize, 6usize, 0usize, 2usize, 72usize, 91usize, 1usize, 0usize, 4usize, 14usize, 95usize, 8usize, 24usize, 2usize, 4usize, 8usize, 145usize, 7usize, 4usize, 16usize];
const FN_294_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 16usize, 8usize, 24usize, 19usize, 112usize, 18usize, 14usize, 19usize, 95usize];
const FN_295_CALLEES: &[usize] = &[0usize, 87usize, 92usize, 79usize, 4usize, 16usize, 8usize, 24usize, 1usize, 1usize, 16usize, 4usize, 95usize];
const FN_296_CALLEES: &[usize] = &[0usize, 125usize, 24usize, 91usize, 72usize, 92usize, 1usize];
const FN_297_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 145usize, 4usize];
const FN_298_CALLEES: &[usize] = &[0usize, 125usize, 4usize, 1usize, 12usize, 0usize, 0usize];
const FN_299_CALLEES: &[usize] = &[0usize, 16usize, 10usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 9usize, 4usize, 92usize, 6usize, 5usize, 4usize, 10usize, 10usize, 0usize, 91usize, 0usize, 14usize, 1usize, 95usize];
const FN_300_CALLEES: &[usize] = &[0usize, 125usize, 1usize, 24usize, 91usize, 145usize, 72usize, 4usize, 16usize, 14usize, 95usize];
const FN_301_CALLEES: &[usize] = &[0usize, 91usize, 4usize, 8usize, 10usize, 4usize, 22usize, 147usize, 148usize, 143usize, 127usize];
const FN_302_CALLEES: &[usize] = &[0usize, 70usize];
const FN_303_CALLEES: &[usize] = &[91usize];
const FN_317_CALLEES: &[usize] = &[4usize];
const FN_349_CALLEES: &[usize] = &[91usize];
const FN_364_CALLEES: &[usize] = &[91usize];
const FN_365_CALLEES: &[usize] = &[91usize];
const FN_366_CALLEES: &[usize] = &[91usize];
const FN_367_CALLEES: &[usize] = &[91usize];
const FN_370_CALLEES: &[usize] = &[91usize];
const FN_380_CALLEES: &[usize] = &[4usize];
const FN_387_CALLEES: &[usize] = &[91usize];
const FN_390_CALLEES: &[usize] = &[134usize, 135usize];
const FN_396_CALLEES: &[usize] = &[91usize];
const FN_406_CALLEES: &[usize] = &[91usize];
const FN_408_CALLEES: &[usize] = &[4usize];
const FN_414_CALLEES: &[usize] = &[91usize];
const FN_415_CALLEES: &[usize] = &[91usize];
const FN_416_CALLEES: &[usize] = &[91usize];
const FN_417_CALLEES: &[usize] = &[91usize];
const FN_418_CALLEES: &[usize] = &[91usize];
const FN_419_CALLEES: &[usize] = &[153usize];
const FN_420_CALLEES: &[usize] = &[125usize, 112usize, 152usize];
const FN_424_CALLEES: &[usize] = &[91usize];
const FN_426_CALLEES: &[usize] = &[91usize];
const FN_427_CALLEES: &[usize] = &[91usize];
const FN_428_CALLEES: &[usize] = &[0usize, 91usize, 90usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_77db9a92ff7a, step: None, globals: &[], callees: FN_287_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_d1dfbfd0ecd5, step: None, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_982f38232e25, step: Some(ctb_wasm_sub_85899_83092_3::ChunkFns::f_982f38232e25_step), globals: &[], callees: FN_290_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_287f257ed76c, step: Some(ctb_wasm_sub_85899_84192_1::ChunkFns::f_287f257ed76c_step), globals: &[], callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e4ff2f79de87, step: None, globals: &[], callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_4::ChunkFns::f_3886006b0af0, step: Some(ctb_wasm_sub_85899_83092_4::ChunkFns::f_3886006b0af0_step), globals: &[], callees: FN_292_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e3c76975f3b3, step: None, globals: &[], callees: FN_205_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_84192::ChunkFns::f_3f11a748481b, step: None, globals: &[], callees: FN_291_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e0834b204aaf, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_f0416da1b6ea, step: None, globals: &[], callees: FN_251_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_5706b41859e8, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_5706b41859e8_step), globals: &[], callees: FN_249_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_65ed39f8da35, step: None, globals: &[], callees: FN_283_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_24af805284a2, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_24af805284a2_step), globals: &[], callees: FN_281_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3ffd74b46fe9, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_3ffd74b46fe9_step), globals: &[], callees: FN_280_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_5b23e5136797, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_5b23e5136797_step), globals: &[], callees: FN_279_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_006115e2f149, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_006115e2f149_step), globals: &[], callees: FN_244_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_cfb1f76c67ae, step: None, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_b27bc469d0b4, step: None, globals: &[], callees: FN_269_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_e091749f15a8, step: None, globals: &[], callees: FN_243_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_fd90bfcb4b9a, step: None, globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3416e7baa419, step: Some(ctb_wasm_sub_85899_83092_3::ChunkFns::f_3416e7baa419_step), globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_558dddc37a4a, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e17485966f96, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e17485966f96_step), globals: &[], callees: FN_271_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_c41548ff9f0a, step: None, globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_4::ChunkFns::f_66b6ef8364c9, step: Some(ctb_wasm_sub_85899_83092_4::ChunkFns::f_66b6ef8364c9_step), globals: &[], callees: FN_293_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_84192_2::ChunkFns::f_94f39cbba021, step: None, globals: &[], callees: FN_298_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2575dab4464c, step: None, globals: FN_77_GLOBALS, callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2d4bea653001, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_2d4bea653001_step), globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_bf20c03f463a, step: None, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_9552ca735322, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_b6d4ada8fbbe, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_1c77fda7c66b, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_e3fe5725efa3, step: Some(ctb_wasm_sub_85899_84192_1::ChunkFns::f_e3fe5725efa3_step), globals: &[], callees: FN_300_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_dd6cee8d519c, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_dd6cee8d519c_step), globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_064ea8b58b4a, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_064ea8b58b4a_step), globals: &[], callees: FN_277_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_4bde2032203a, step: None, globals: &[], callees: FN_216_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c3475e0185ef, step: None, globals: &[], callees: FN_12_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_354f0c2ef596, step: None, globals: &[], callees: FN_13_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cc1f4320ad2b, step: None, globals: &[], callees: FN_14_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_357e8a367fa4, step: None, globals: &[], callees: FN_15_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b_step), globals: &[], callees: FN_16_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5298e04d048e, step: None, globals: &[], callees: FN_17_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3f3436189a48, step: None, globals: &[], callees: FN_18_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d525914873d9, step: None, globals: &[], callees: FN_19_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_69dfafaa3e98, step: None, globals: &[], callees: FN_21_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cd530265b1d6, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cd530265b1d6_step), globals: &[], callees: FN_22_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7fda3c5d9aa4, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_7fda3c5d9aa4_step), globals: &[], callees: FN_23_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_12e6e450bd4f, step: None, globals: &[], callees: FN_24_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_537c9be479f8, step: None, globals: FN_25_GLOBALS, callees: FN_25_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4e7c496cb694, step: None, globals: FN_26_GLOBALS, callees: FN_26_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_27_GLOBALS, callees: FN_27_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_28_GLOBALS, callees: FN_28_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_29_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_30_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_31_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c51edd93354f, step: None, globals: &[], callees: FN_33_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_9663f9a026bd, step: None, globals: &[], callees: FN_34_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0da42f8f8995, step: None, globals: FN_35_GLOBALS, callees: FN_35_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0da42f8f8995, step: None, globals: FN_36_GLOBALS, callees: FN_36_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_43841176cf48, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_43841176cf48_step), globals: &[], callees: FN_37_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_43841176cf48, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_43841176cf48_step), globals: &[], callees: FN_38_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_9782f055a527, step: None, globals: &[], callees: FN_43_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73941fddd647, step: None, globals: FN_44_GLOBALS, callees: FN_44_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6be2424636c6, step: None, globals: &[], callees: FN_45_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4cc94ea0b07a, step: None, globals: &[], callees: FN_46_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_47_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_48_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_49_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_50_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_51_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_52_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_53_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_54_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_55_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2f89acb9f057, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_2f89acb9f057_step), globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_aed1277777ab, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c3475e0185ef, step: None, globals: &[], callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_354f0c2ef596, step: None, globals: &[], callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_65771b00fae0, step: None, globals: &[], callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_357e8a367fa4, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b_step), globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5298e04d048e, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612_step), globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612_step), globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612_step), globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c06aa065d7fb, step: None, globals: &[], callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e20e58a9b56e, step: None, globals: &[], callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_90f1d49bfaff, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_90f1d49bfaff_step), globals: FN_120_GLOBALS, callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_376a2c9a1981, step: None, globals: FN_121_GLOBALS, callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_122_GLOBALS, callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_123_GLOBALS, callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5c247a65eb22, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2157b05d0cf5, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_a88477485f0e, step: None, globals: &[], callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d3479f39fe98, step: None, globals: FN_132_GLOBALS, callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_35f6dd36a552, step: None, globals: FN_133_GLOBALS, callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_e633140ffeba, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_acba832c74f2, step: None, globals: FN_149_GLOBALS, callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_762236bf623a, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_762236bf623a_step), globals: &[], callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_364b1dbaee10, step: None, globals: &[], callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_544a7d6baff6, step: None, globals: &[], callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c3475e0185ef, step: None, globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_354f0c2ef596, step: None, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_017a9975513b, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_38523cae857f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_38523cae857f_step), globals: &[], callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8ecb732b3635, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_8ecb732b3635_step), globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_6e1e5a640697, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_6e1e5a640697_step), globals: FN_180_GLOBALS, callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0565e4414869, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_0565e4414869_step), globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_50506651af81, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_50506651af81_step), globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_8b65e7f8efcf, step: None, globals: &[], callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_05d695297584, step: None, globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e43f43288c7a, step: None, globals: FN_185_GLOBALS, callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0cc895eb398f, step: None, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_cc9f3ba29873, step: None, globals: &[], callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_00600916f445, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_00600916f445_step), globals: &[], callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_154f40bc80cb, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ccb2b153e0b3, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_81aaf577d58e, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_4e9d26accd13, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_6816ad7743d7, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_110ac9dd893f, step: None, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_1f000cdf9108, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_2::ChunkFns::f_8a167f8d9f8a, step: None, globals: &[], callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2cdce2d07fd3, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ab1422780d4d, step: None, globals: &[], callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa9ae9d855d5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3b12fc430d05, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e14bccc43fda, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2bb9498651a4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0260e27561b7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_50a8aa929a4e, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6b201c7793d9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7c60ad4fd591, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0135d9aa351d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_05275c674cef, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_17e7d6020573, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_415dac53efde, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ea9d9ce995ad, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d173a6c779a9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a30181a0bc37, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_09fe1e6a6bcf, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ab1422780d4d, step: None, globals: &[], callees: FN_380_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a30181a0bc37, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0f1d4d9c6614, step: None, globals: &[], callees: FN_390_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa9ae9d855d5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_01e089db3564, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4ee73c7c3de5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9a0ddc7cfae8, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa9ae9d855d5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cbd30f314254, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_32a0d4d3ef30, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_406_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ab1422780d4d, step: None, globals: &[], callees: FN_408_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_21fc3127218b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_364f639db195, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2695be77262d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa4006f5049a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_832b4bcc69ce, step: None, globals: &[], callees: FN_415_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_419_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1d94e8ff43de, step: None, globals: &[], callees: FN_420_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_424_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_875f59036c9b, step: None, globals: &[], callees: FN_42_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_8341680187b1, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_8341680187b1, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2769c1b37d92, step: None, globals: &[], callees: FN_297_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_84192::ChunkFns::f_d496764a35f5, step: None, globals: &[], callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2e7d1ac59962, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_2e7d1ac59962_step), globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_097fdb4aa362, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_39748ca72535, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_39748ca72535_step), globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0b31828900ec, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_0b31828900ec_step), globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e33a42c42d92, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_4ac91d9c5a03, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_28b83e2c20f4, step: None, globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_681d7bbd41ab, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_681d7bbd41ab_step), globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_418_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e696b6c06c6f, step: None, globals: &[], callees: FN_221_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_14c9154da46c, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_387_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_427_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_a78a7a894ab1, step: None, globals: &[], callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b5ca096f3c9a, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_b5ca096f3c9a_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2dfdce0dec87, step: None, globals: &[], callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_08da0b621310, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4fb2f5731acb, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2df7788a6161, step: None, globals: &[], callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_874dd732753d, step: None, globals: &[], callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_538c9d59abd0, step: None, globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_8a66666b8c44, step: None, globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_544186fccd95, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_992fae33d9ea, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_483a6e4d9e24, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ee7e74da04d2, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_cf3c25165537, step: None, globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_83b08e2eee60, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_e2f4a4ef16a6, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2f2daf28f1f3, step: None, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_48759f4dffc7, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_7402e46ed610, step: None, globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_9bf89b6bf414, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_3dea3a5e3b79, step: None, globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_7b8a4b8d2d83, step: None, globals: &[], callees: FN_299_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5d068ec32d21, step: None, globals: &[], callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b2cc7dbce0a7, step: None, globals: &[], callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_03890dcff509, step: None, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_12a5eba83aff, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_12a5eba83aff_step), globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_3794284d0240, step: None, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e96ea9dc193f, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_414_CALLEES },
];

static BOUND_SIG_P_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_3_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_4_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1683fe470e89, step: None, globals: FN_5_GLOBALS, callees: FN_5_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e9acc1e7e8a8, step: None, globals: FN_6_GLOBALS, callees: FN_6_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b7844aa46a78, step: None, globals: FN_7_GLOBALS, callees: FN_7_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cf7fca72e536, step: None, globals: FN_8_GLOBALS, callees: FN_8_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0de72da6e707, step: None, globals: FN_9_GLOBALS, callees: FN_9_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7d5da43ea591, step: None, globals: FN_11_GLOBALS, callees: FN_11_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_077ec8f1f8cf, step: None, globals: &[], callees: FN_32_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6f42153fd4a7, step: None, globals: &[], callees: FN_39_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_648567787d83, step: None, globals: &[], callees: FN_40_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8342713476ac, step: None, globals: &[], callees: FN_41_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f_step), globals: &[], callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_f3b2432207b6, step: None, globals: &[], callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_628a91205acb, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1549aea9d368, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_1549aea9d368_step), globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_65d9fe9a59f8, step: None, globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6b4a44e24877, step: None, globals: FN_64_GLOBALS, callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_69644f3d49cb, step: None, globals: &[], callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6ba7aca443fe, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0beae9795c32, step: None, globals: &[], callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_ccbf178e4e30, step: None, globals: &[], callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d511783b9e7e, step: None, globals: &[], callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_04249f4a045a, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_eebab286deb8, step: None, globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cb00f38725f0, step: None, globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_320175889d27, step: None, globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3a1d7e4c52ec, step: None, globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f_step), globals: &[], callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_dd8cba544858, step: None, globals: &[], callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727_step), globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e818defb9d7c, step: None, globals: FN_99_GLOBALS, callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_99ed01acf87b, step: None, globals: FN_100_GLOBALS, callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b00d8845b39a, step: None, globals: FN_101_GLOBALS, callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_43be9eb84c8c, step: None, globals: FN_102_GLOBALS, callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1683fe470e89, step: None, globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e9acc1e7e8a8, step: None, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b7844aa46a78, step: None, globals: FN_105_GLOBALS, callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_02a16ba77a23, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_02a16ba77a23_step), globals: FN_115_GLOBALS, callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_9ac1833b3c8b, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_9ac1833b3c8b_step), globals: FN_116_GLOBALS, callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_670a7cc0317f, step: None, globals: FN_117_GLOBALS, callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_077ec8f1f8cf, step: None, globals: &[], callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363_step), globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363_step), globals: &[], callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363_step), globals: &[], callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_f7ade99a13ff, step: None, globals: FN_137_GLOBALS, callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_1aa85230c927, step: None, globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3ac861ef9474, step: None, globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cf84e007e359, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_de6a2528be13, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c9a571edbe1f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c9a571edbe1f_step), globals: &[], callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7c588c8f2699, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_7c588c8f2699_step), globals: &[], callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_a0c4d6e38317, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_a0c4d6e38317_step), globals: &[], callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727_step), globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3f0c4f145627, step: None, globals: FN_158_GLOBALS, callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1fa6376f396a, step: None, globals: FN_159_GLOBALS, callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_de6708905a1c, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_de6708905a1c_step), globals: FN_160_GLOBALS, callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1_step), globals: FN_161_GLOBALS, callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be_step), globals: FN_162_GLOBALS, callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_639e4714cd6e, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_639e4714cd6e_step), globals: FN_163_GLOBALS, callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1_step), globals: FN_164_GLOBALS, callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be_step), globals: FN_165_GLOBALS, callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cbcfba845ae5, step: None, globals: FN_175_GLOBALS, callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_30cc389c0f84, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_30cc389c0f84_step), globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a82d411b4c2d, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_76503d988970, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_137a76fa0ea3, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_935263223d9f, step: None, globals: &[], callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_7009760eafe7, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_62d1a1f21a40, step: None, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_384c1748e79f, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_90e10156fd55, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_341437f1b216, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_05a03e4d82db, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_55c2957ccbd2, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_b4c073ba0967, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_b4b6571f4e27, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_b4b6571f4e27_step), globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_35556499b013, step: None, globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_d6afb4ea3629, step: None, globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_c2585e44e9b1, step: None, globals: &[], callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_8b0f21141b6f, step: None, globals: &[], callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_176f5cca0f71, step: None, globals: &[], callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d31648c695b2, step: None, globals: &[], callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0209bf5e4566, step: Some(ctb_wasm_sub_85899_83092_3::ChunkFns::f_0209bf5e4566_step), globals: &[], callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4b0d149022f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1bd693fbca57, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2e094e29f669, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_f89cc13f486e, step: None, globals: &[], callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4b5f67b4d34f, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_650d2dcfa171, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c88f7aec9f41, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c88f7aec9f41, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0109d1e70e2e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_0f5ba994fe97, step: None, globals: &[], callees: FN_259_CALLEES },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b61d7618895a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b2486a3e1acb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d5f23a9f3513, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_1_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_ea0e2f37f9be, step: None, globals: &[], callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_db654497aa66, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3273f57b5dbb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_39d533c81bb8, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4fb0cbf8bc7d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_30250a46708a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_16cfe89e68ec, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_88306156d19e, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_911072cb2118, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_73858123711b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4fb0cbf8bc7d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_426_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_82d4622b7870, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fef8878682fd, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_72aca109d1c6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_409dbcdd7d21, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f94216847da2, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a350a5ff52da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f704b5f5a7d7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ae6554e80190, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a350a5ff52da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_72aca109d1c6, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7f921a2e0bae, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cf5d3201a471, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cf5d3201a471_step), globals: &[], callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7c7facfd4f1b, step: None, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_f79c1b16319d, step: None, globals: FN_151_GLOBALS, callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4cd0b81bb519, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_4cd0b81bb519_step), globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2a0326e0e53a, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_2a0326e0e53a_step), globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_f8ad94c0c56e, step: None, globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a2cbc6a6adf, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7b290094a1d0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9a63145a4e81, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_416_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_417_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6ded545170db, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0683dc88b8af, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0683dc88b8af, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_1021edbb353f, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_1021edbb353f_step), globals: &[], callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a2b8a12efcb9, step: None, globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_1872fa47db22, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_1872fa47db22_step), globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_428_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_031f3de91df6, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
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
    sig_p_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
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
    (2229905u128, [0x80, 0x73, 0x61, 0x2f, 0xfb, 0xa3, 0xc0, 0x23, 0x5f, 0x4e, 0xe3, 0x9d, 0xb0, 0xd2, 0xbd, 0xbf, 0xa7, 0x45, 0x55, 0xae, 0x6a, 0x5a, 0x25, 0x1b, 0xcc, 0x87, 0x65, 0x8e, 0xf0, 0x51, 0xd0, 0xc6]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_88792/f1681@l8589992763",
    accounting_version: 2u32,
    wasm_sha256: [0x19, 0x6a, 0xd9, 0x15, 0x9c, 0x4f, 0xc8, 0xe6, 0x74, 0xc7, 0xb1, 0xfa, 0xf0, 0x17, 0xab, 0x03, 0x21, 0x8e, 0x42, 0xfb, 0x5c, 0xb6, 0x10, 0xbe, 0xc2, 0x77, 0x50, 0xeb, 0x5a, 0xc4, 0x74, 0xa0],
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
const FN_0_CALLEES: &[usize] = &[91usize];
const FN_1_CALLEES: &[usize] = &[0usize, 91usize];
const FN_2_CALLEES: &[usize] = &[0usize, 91usize];
const FN_3_CALLEES: &[usize] = &[0usize, 1usize, 91usize];
const FN_4_CALLEES: &[usize] = &[0usize, 2usize, 91usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 4usize, 91usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 10usize, 91usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 11usize, 91usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 0usize, 91usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 12usize, 91usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 6usize, 1usize, 91usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 110usize, 3usize, 91usize];
const FN_12_CALLEES: &[usize] = &[0usize, 111usize];
const FN_13_CALLEES: &[usize] = &[0usize, 111usize];
const FN_14_CALLEES: &[usize] = &[0usize, 7usize, 8usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize, 92usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize, 92usize];
const FN_18_CALLEES: &[usize] = &[0usize, 0usize, 8usize, 91usize];
const FN_19_CALLEES: &[usize] = &[0usize, 1usize, 8usize, 91usize];
const FN_20_CALLEES: &[usize] = &[0usize, 2usize, 0usize, 3usize, 4usize, 1usize, 5usize, 91usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 6usize, 0usize, 91usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 7usize, 1usize, 5usize, 0usize, 9usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 111usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 91usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 91usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 91usize];
const FN_29_CALLEES: &[usize] = &[0usize, 2usize, 91usize];
const FN_30_CALLEES: &[usize] = &[0usize, 5usize, 91usize];
const FN_31_CALLEES: &[usize] = &[0usize, 7usize, 91usize];
const FN_32_CALLEES: &[usize] = &[0usize, 2usize, 91usize];
const FN_33_CALLEES: &[usize] = &[0usize, 112usize, 113usize, 1usize, 114usize, 0usize, 5usize, 91usize];
const FN_34_CALLEES: &[usize] = &[0usize, 112usize, 113usize, 0usize, 114usize, 1usize, 5usize, 91usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 115usize, 91usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 115usize, 91usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 116usize, 112usize, 19usize, 114usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 116usize, 112usize, 20usize, 114usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 7usize, 13usize, 117usize];
const FN_40_CALLEES: &[usize] = &[0usize, 7usize, 14usize, 117usize];
const FN_41_CALLEES: &[usize] = &[0usize, 15usize, 117usize];
const FN_42_CALLEES: &[usize] = &[0usize, 113usize, 0usize, 2usize, 114usize];
const FN_43_CALLEES: &[usize] = &[0usize, 113usize, 1usize, 5usize, 91usize, 114usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 111usize, 91usize, 2usize, 4usize, 8usize, 9usize, 110usize, 93usize, 2usize, 7usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 118usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 91usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 91usize];
const FN_47_CALLEES: &[usize] = &[0usize, 13usize, 92usize];
const FN_48_CALLEES: &[usize] = &[0usize, 14usize, 92usize];
const FN_49_CALLEES: &[usize] = &[0usize, 15usize, 92usize];
const FN_50_CALLEES: &[usize] = &[0usize, 27usize, 92usize];
const FN_51_CALLEES: &[usize] = &[0usize, 28usize, 92usize];
const FN_52_CALLEES: &[usize] = &[0usize, 28usize, 92usize];
const FN_53_CALLEES: &[usize] = &[0usize, 28usize, 92usize];
const FN_54_CALLEES: &[usize] = &[0usize, 21usize, 92usize];
const FN_55_CALLEES: &[usize] = &[0usize, 22usize, 92usize];
const FN_56_CALLEES: &[usize] = &[0usize, 91usize];
const FN_57_CALLEES: &[usize] = &[0usize, 91usize];
const FN_58_CALLEES: &[usize] = &[0usize, 0usize];
const FN_59_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 91usize];
const FN_60_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 91usize];
const FN_61_CALLEES: &[usize] = &[0usize, 1usize, 91usize];
const FN_62_CALLEES: &[usize] = &[0usize, 14usize];
const FN_63_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 5usize];
const FN_64_GLOBALS: &[usize] = &[15usize];
const FN_64_CALLEES: &[usize] = &[0usize, 18usize, 10usize, 10usize];
const FN_65_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 5usize];
const FN_66_GLOBALS: &[usize] = &[15usize];
const FN_66_CALLEES: &[usize] = &[0usize, 20usize, 10usize, 10usize];
const FN_67_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 13usize, 9usize, 114usize, 119usize, 117usize, 120usize, 1usize, 4usize];
const FN_68_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 11usize, 13usize, 121usize, 0usize, 122usize, 113usize, 114usize, 2usize, 117usize, 13usize, 9usize, 119usize, 120usize, 20usize, 94usize, 123usize];
const FN_69_CALLEES: &[usize] = &[0usize, 0usize, 9usize, 0usize, 95usize];
const FN_70_CALLEES: &[usize] = &[0usize, 0usize, 4usize, 9usize, 0usize, 95usize];
const FN_71_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 2usize, 91usize, 22usize, 124usize, 2usize, 4usize, 125usize, 126usize, 127usize, 128usize, 96usize, 1usize, 10usize, 0usize, 8usize, 19usize, 17usize, 112usize, 121usize, 117usize, 2usize, 12usize, 1usize, 5usize];
const FN_72_CALLEES: &[usize] = &[0usize, 4usize, 0usize, 16usize, 8usize, 0usize, 92usize, 91usize, 14usize, 95usize];
const FN_73_CALLEES: &[usize] = &[0usize, 19usize, 112usize, 14usize, 91usize];
const FN_74_CALLEES: &[usize] = &[0usize, 25usize, 14usize, 91usize];
const FN_75_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 16usize, 14usize, 14usize, 8usize, 22usize, 96usize, 16usize, 19usize, 112usize, 4usize, 20usize, 95usize];
const FN_76_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 16usize, 14usize, 14usize, 19usize, 112usize, 95usize];
const FN_77_GLOBALS: &[usize] = &[8usize];
const FN_77_CALLEES: &[usize] = &[0usize, 111usize, 14usize, 15usize, 91usize, 16usize, 14usize, 17usize, 2usize, 10usize, 117usize, 15usize, 20usize, 5usize, 10usize, 10usize, 23usize, 95usize];
const FN_78_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_79_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_80_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 8usize, 3usize, 16usize, 14usize, 14usize, 2usize, 16usize, 5usize, 22usize, 128usize, 96usize, 117usize, 126usize, 123usize, 122usize, 10usize, 4usize, 95usize];
const FN_81_CALLEES: &[usize] = &[0usize, 19usize, 112usize];
const FN_82_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 8usize];
const FN_83_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 28usize, 0usize];
const FN_84_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 2usize, 91usize, 24usize, 19usize, 112usize, 4usize];
const FN_85_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 24usize, 19usize, 129usize, 91usize, 9usize, 4usize, 8usize, 112usize, 95usize, 7usize, 10usize, 11usize, 13usize];
const FN_86_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 10usize, 2usize, 91usize, 24usize, 19usize, 129usize, 16usize, 8usize, 112usize, 95usize, 9usize, 14usize];
const FN_87_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 10usize, 91usize, 24usize, 19usize, 129usize, 20usize, 92usize, 21usize, 112usize, 9usize, 8usize, 5usize, 4usize, 95usize, 113usize, 130usize, 114usize, 94usize, 13usize];
const FN_88_GLOBALS: &[usize] = &[8usize];
const FN_88_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 92usize, 91usize, 19usize, 2usize, 0usize, 17usize];
const FN_89_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 24usize, 19usize, 129usize, 91usize, 4usize, 5usize, 92usize, 29usize, 7usize, 9usize, 8usize, 112usize, 5usize, 4usize, 95usize, 10usize, 113usize, 130usize, 114usize, 94usize, 123usize, 128usize, 122usize, 13usize, 126usize];
const FN_90_CALLEES: &[usize] = &[0usize, 91usize];
const FN_91_CALLEES: &[usize] = &[0usize, 91usize];
const FN_92_CALLEES: &[usize] = &[0usize, 0usize];
const FN_93_CALLEES: &[usize] = &[0usize, 3usize, 11usize];
const FN_94_CALLEES: &[usize] = &[0usize, 4usize, 11usize, 91usize];
const FN_95_CALLEES: &[usize] = &[0usize, 6usize, 3usize];
const FN_96_CALLEES: &[usize] = &[0usize, 91usize];
const FN_97_CALLEES: &[usize] = &[0usize, 1usize, 91usize];
const FN_98_CALLEES: &[usize] = &[0usize, 2usize, 91usize];
const FN_99_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_99_CALLEES: &[usize] = &[0usize, 3usize, 6usize, 30usize, 91usize];
const FN_100_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_100_CALLEES: &[usize] = &[0usize, 32usize, 91usize, 31usize];
const FN_101_GLOBALS: &[usize] = &[1usize];
const FN_101_CALLEES: &[usize] = &[0usize, 3usize, 11usize, 4usize, 91usize];
const FN_102_GLOBALS: &[usize] = &[1usize];
const FN_102_CALLEES: &[usize] = &[0usize, 38usize, 92usize, 91usize, 6usize, 12usize, 18usize];
const FN_103_GLOBALS: &[usize] = &[1usize];
const FN_103_CALLEES: &[usize] = &[0usize, 4usize, 91usize];
const FN_104_GLOBALS: &[usize] = &[1usize];
const FN_104_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 10usize, 91usize];
const FN_105_GLOBALS: &[usize] = &[1usize];
const FN_105_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 11usize, 91usize];
const FN_106_CALLEES: &[usize] = &[0usize, 131usize];
const FN_107_CALLEES: &[usize] = &[0usize, 131usize];
const FN_108_CALLEES: &[usize] = &[0usize, 3usize, 13usize, 11usize, 8usize];
const FN_109_CALLEES: &[usize] = &[0usize, 42usize, 92usize];
const FN_110_CALLEES: &[usize] = &[0usize, 42usize];
const FN_111_CALLEES: &[usize] = &[0usize, 42usize, 92usize];
const FN_112_CALLEES: &[usize] = &[0usize, 31usize, 6usize, 30usize];
const FN_113_CALLEES: &[usize] = &[0usize, 31usize, 7usize, 30usize];
const FN_114_CALLEES: &[usize] = &[0usize, 31usize, 8usize, 30usize];
const FN_115_GLOBALS: &[usize] = &[16usize];
const FN_115_CALLEES: &[usize] = &[0usize, 47usize];
const FN_116_GLOBALS: &[usize] = &[8usize];
const FN_116_CALLEES: &[usize] = &[0usize, 32usize, 31usize, 7usize];
const FN_117_GLOBALS: &[usize] = &[19usize, 16usize, 1usize];
const FN_117_CALLEES: &[usize] = &[0usize, 131usize, 91usize, 43usize];
const FN_118_CALLEES: &[usize] = &[0usize, 46usize, 3usize, 11usize, 12usize, 6usize];
const FN_119_CALLEES: &[usize] = &[0usize, 47usize, 3usize, 11usize, 12usize, 6usize];
const FN_120_GLOBALS: &[usize] = &[16usize];
const FN_120_CALLEES: &[usize] = &[0usize, 131usize, 44usize, 11usize, 92usize, 8usize, 32usize, 132usize, 0usize, 3usize];
const FN_121_GLOBALS: &[usize] = &[16usize, 19usize, 18usize];
const FN_121_CALLEES: &[usize] = &[0usize, 131usize, 92usize];
const FN_122_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_122_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 91usize];
const FN_123_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_123_CALLEES: &[usize] = &[0usize, 50usize, 47usize, 91usize];
const FN_124_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_124_CALLEES: &[usize] = &[0usize, 51usize, 48usize, 91usize];
const FN_125_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize, 1usize];
const FN_125_CALLEES: &[usize] = &[0usize, 131usize, 91usize, 44usize, 26usize, 30usize, 32usize, 132usize, 43usize];
const FN_126_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize];
const FN_126_CALLEES: &[usize] = &[0usize, 131usize, 91usize, 44usize, 26usize, 30usize, 32usize, 43usize];
const FN_127_CALLEES: &[usize] = &[0usize, 57usize, 92usize, 32usize, 91usize, 46usize, 47usize];
const FN_128_CALLEES: &[usize] = &[0usize, 2usize, 91usize];
const FN_129_CALLEES: &[usize] = &[0usize, 5usize, 91usize];
const FN_130_CALLEES: &[usize] = &[0usize, 7usize, 91usize];
const FN_131_CALLEES: &[usize] = &[0usize, 2usize, 91usize];
const FN_132_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_132_CALLEES: &[usize] = &[0usize, 115usize, 91usize, 31usize, 19usize, 30usize];
const FN_133_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_133_CALLEES: &[usize] = &[0usize, 115usize, 91usize, 112usize, 3usize, 113usize, 0usize, 114usize, 1usize, 5usize, 2usize, 4usize];
const FN_134_CALLEES: &[usize] = &[0usize, 31usize, 9usize];
const FN_135_CALLEES: &[usize] = &[0usize, 31usize, 10usize];
const FN_136_CALLEES: &[usize] = &[0usize, 31usize, 11usize];
const FN_137_GLOBALS: &[usize] = &[19usize];
const FN_137_CALLEES: &[usize] = &[0usize, 131usize];
const FN_138_CALLEES: &[usize] = &[0usize, 45usize, 92usize];
const FN_139_CALLEES: &[usize] = &[0usize, 53usize, 92usize];
const FN_140_CALLEES: &[usize] = &[0usize, 54usize, 92usize];
const FN_141_CALLEES: &[usize] = &[0usize, 55usize, 92usize];
const FN_142_CALLEES: &[usize] = &[0usize, 56usize, 92usize];
const FN_143_CALLEES: &[usize] = &[0usize, 52usize, 92usize, 57usize];
const FN_144_CALLEES: &[usize] = &[0usize, 57usize, 92usize];
const FN_145_CALLEES: &[usize] = &[0usize, 58usize, 92usize];
const FN_146_CALLEES: &[usize] = &[0usize, 62usize, 92usize];
const FN_147_CALLEES: &[usize] = &[0usize, 63usize, 92usize];
const FN_148_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 10usize, 25usize, 112usize, 4usize, 0usize];
const FN_149_GLOBALS: &[usize] = &[21usize];
const FN_149_CALLEES: &[usize] = &[0usize, 52usize, 4usize, 4usize, 91usize];
const FN_150_CALLEES: &[usize] = &[0usize, 4usize, 4usize];
const FN_151_GLOBALS: &[usize] = &[21usize];
const FN_151_CALLEES: &[usize] = &[0usize, 4usize, 2usize, 10usize, 0usize, 112usize, 91usize];
const FN_152_GLOBALS: &[usize] = &[21usize];
const FN_152_CALLEES: &[usize] = &[0usize, 112usize, 91usize];
const FN_153_CALLEES: &[usize] = &[0usize, 96usize, 54usize];
const FN_154_CALLEES: &[usize] = &[0usize, 2usize, 10usize, 0usize, 91usize, 73usize];
const FN_155_CALLEES: &[usize] = &[0usize, 44usize, 56usize, 32usize, 73usize];
const FN_156_CALLEES: &[usize] = &[0usize, 11usize, 4usize, 1usize, 5usize, 73usize, 1usize];
const FN_157_CALLEES: &[usize] = &[0usize, 6usize, 6usize];
const FN_158_GLOBALS: &[usize] = &[8usize];
const FN_158_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 91usize, 25usize, 1usize, 1usize, 5usize, 0usize];
const FN_159_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_159_CALLEES: &[usize] = &[0usize, 91usize, 59usize];
const FN_160_GLOBALS: &[usize] = &[16usize, 1usize, 19usize];
const FN_160_CALLEES: &[usize] = &[0usize, 59usize, 92usize, 91usize, 0usize, 111usize, 36usize, 45usize];
const FN_161_GLOBALS: &[usize] = &[1usize];
const FN_161_CALLEES: &[usize] = &[0usize, 60usize, 92usize, 91usize, 2usize];
const FN_162_GLOBALS: &[usize] = &[1usize];
const FN_162_CALLEES: &[usize] = &[0usize, 60usize, 92usize, 91usize, 3usize];
const FN_163_GLOBALS: &[usize] = &[1usize];
const FN_163_CALLEES: &[usize] = &[0usize, 60usize, 92usize, 91usize, 4usize];
const FN_164_GLOBALS: &[usize] = &[1usize];
const FN_164_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 91usize, 38usize];
const FN_165_GLOBALS: &[usize] = &[1usize];
const FN_165_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 91usize, 39usize];
const FN_166_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 4usize, 17usize, 2usize, 5usize, 8usize, 23usize, 1usize, 1usize, 2usize, 10usize, 1usize, 0usize, 7usize, 15usize, 95usize, 73usize];
const FN_167_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 10usize, 10usize, 25usize, 113usize, 130usize];
const FN_168_CALLEES: &[usize] = &[0usize, 132usize, 75usize, 97usize];
const FN_169_CALLEES: &[usize] = &[0usize, 133usize];
const FN_170_CALLEES: &[usize] = &[0usize, 133usize];
const FN_171_CALLEES: &[usize] = &[0usize, 76usize, 136usize];
const FN_172_CALLEES: &[usize] = &[0usize, 76usize, 137usize];
const FN_173_CALLEES: &[usize] = &[0usize, 76usize, 138usize];
const FN_174_CALLEES: &[usize] = &[0usize, 76usize, 110usize];
const FN_175_GLOBALS: &[usize] = &[21usize];
const FN_175_CALLEES: &[usize] = &[0usize, 53usize, 92usize, 91usize];
const FN_176_CALLEES: &[usize] = &[0usize, 91usize];
const FN_177_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 4usize, 17usize, 8usize, 25usize, 1usize, 2usize, 10usize, 15usize, 0usize, 7usize, 95usize];
const FN_178_CALLEES: &[usize] = &[0usize, 4usize, 17usize, 8usize, 25usize, 1usize, 4usize, 9usize, 10usize, 10usize, 15usize, 95usize, 52usize];
const FN_179_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 91usize, 4usize, 26usize, 8usize, 25usize, 1usize, 23usize, 3usize, 2usize, 10usize, 1usize, 0usize, 95usize, 52usize];
const FN_180_GLOBALS: &[usize] = &[21usize];
const FN_180_CALLEES: &[usize] = &[0usize, 134usize, 83usize, 73usize, 75usize, 139usize, 138usize, 84usize];
const FN_181_CALLEES: &[usize] = &[0usize, 67usize, 86usize];
const FN_182_CALLEES: &[usize] = &[0usize, 132usize, 85usize, 73usize];
const FN_183_CALLEES: &[usize] = &[0usize, 4usize, 23usize, 129usize, 10usize, 10usize, 25usize, 130usize, 113usize];
const FN_184_CALLEES: &[usize] = &[0usize, 75usize, 136usize, 91usize, 139usize, 4usize, 4usize, 25usize, 1usize, 26usize, 10usize, 10usize, 1usize, 5usize, 8usize, 10usize, 1usize, 9usize, 95usize, 52usize, 4usize, 98usize, 114usize, 3usize, 0usize, 2usize, 140usize, 116usize, 5usize, 23usize, 141usize, 142usize, 89usize, 8usize, 9usize];
const FN_185_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_185_CALLEES: &[usize] = &[0usize, 53usize, 91usize, 90usize, 132usize, 73usize];
const FN_186_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_186_CALLEES: &[usize] = &[0usize, 53usize, 91usize, 90usize, 73usize];
const FN_187_CALLEES: &[usize] = &[0usize, 92usize, 92usize, 68usize, 86usize, 91usize];
const FN_188_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 90usize, 73usize];
const FN_189_CALLEES: &[usize] = &[0usize];
const FN_190_CALLEES: &[usize] = &[0usize];
const FN_191_CALLEES: &[usize] = &[0usize];
const FN_192_CALLEES: &[usize] = &[0usize];
const FN_193_CALLEES: &[usize] = &[0usize, 53usize, 92usize];
const FN_194_CALLEES: &[usize] = &[0usize, 91usize, 92usize];
const FN_195_CALLEES: &[usize] = &[0usize, 92usize, 92usize];
const FN_196_CALLEES: &[usize] = &[0usize, 92usize, 92usize];
const FN_197_CALLEES: &[usize] = &[0usize, 93usize, 92usize];
const FN_198_CALLEES: &[usize] = &[0usize, 24usize, 92usize, 88usize, 23usize];
const FN_199_CALLEES: &[usize] = &[0usize, 2usize];
const FN_200_CALLEES: &[usize] = &[0usize, 2usize];
const FN_201_CALLEES: &[usize] = &[0usize, 0usize, 91usize];
const FN_202_CALLEES: &[usize] = &[0usize, 1usize, 91usize];
const FN_203_CALLEES: &[usize] = &[0usize, 91usize];
const FN_204_CALLEES: &[usize] = &[0usize, 91usize];
const FN_205_CALLEES: &[usize] = &[0usize, 91usize];
const FN_206_CALLEES: &[usize] = &[0usize, 0usize, 91usize, 1usize, 0usize];
const FN_207_CALLEES: &[usize] = &[0usize, 91usize, 1usize];
const FN_208_CALLEES: &[usize] = &[0usize, 14usize, 14usize];
const FN_209_CALLEES: &[usize] = &[0usize, 15usize, 14usize];
const FN_210_CALLEES: &[usize] = &[0usize, 1usize];
const FN_211_CALLEES: &[usize] = &[0usize, 25usize, 16usize];
const FN_212_CALLEES: &[usize] = &[0usize, 38usize, 16usize];
const FN_213_CALLEES: &[usize] = &[0usize, 26usize, 16usize];
const FN_214_CALLEES: &[usize] = &[0usize, 4usize, 6usize];
const FN_215_CALLEES: &[usize] = &[0usize, 2usize, 16usize];
const FN_216_CALLEES: &[usize] = &[0usize, 1usize, 16usize];
const FN_217_CALLEES: &[usize] = &[0usize, 4usize, 91usize, 9usize, 10usize, 9usize, 11usize, 143usize, 13usize, 8usize, 5usize, 10usize, 27usize, 95usize];
const FN_218_CALLEES: &[usize] = &[0usize, 5usize, 4usize, 0usize, 91usize, 8usize, 144usize];
const FN_219_CALLEES: &[usize] = &[0usize, 9usize, 4usize, 8usize, 10usize, 13usize, 24usize, 2usize, 11usize, 0usize, 4usize, 95usize];
const FN_220_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 4usize, 8usize, 10usize, 14usize, 24usize, 39usize, 16usize, 4usize];
const FN_221_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 129usize, 4usize];
const FN_222_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 91usize];
const FN_223_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 0usize, 91usize, 4usize, 2usize, 92usize];
const FN_224_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 92usize, 4usize, 4usize, 91usize];
const FN_225_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 9usize, 0usize, 91usize, 2usize, 92usize];
const FN_226_CALLEES: &[usize] = &[0usize, 1usize, 5usize, 92usize, 129usize, 29usize, 7usize, 91usize];
const FN_227_CALLEES: &[usize] = &[0usize, 0usize, 4usize, 9usize, 24usize, 21usize, 129usize, 4usize, 1usize, 8usize, 19usize, 112usize, 16usize, 92usize, 4usize, 4usize, 14usize, 5usize, 95usize, 91usize];
const FN_228_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 20usize, 19usize, 112usize, 115usize, 119usize];
const FN_229_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 10usize, 10usize, 14usize];
const FN_230_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 4usize, 20usize, 21usize, 112usize, 71usize, 91usize, 19usize, 0usize, 1usize, 8usize, 11usize, 2usize, 16usize, 92usize, 14usize, 95usize, 10usize];
const FN_231_CALLEES: &[usize] = &[0usize, 91usize, 145usize];
const FN_232_CALLEES: &[usize] = &[0usize, 112usize, 115usize, 119usize];
const FN_233_CALLEES: &[usize] = &[0usize, 115usize, 119usize, 112usize];
const FN_234_CALLEES: &[usize] = &[0usize, 112usize];
const FN_235_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 4usize, 112usize, 91usize, 1usize, 5usize, 92usize, 142usize, 0usize, 1usize, 0usize, 6usize, 4usize, 4usize, 9usize, 75usize, 14usize, 16usize, 14usize, 95usize, 11usize, 8usize, 13usize, 2usize, 10usize, 0usize, 10usize, 10usize, 8usize, 16usize, 2usize, 76usize, 77usize, 78usize, 5usize, 129usize, 71usize];
const FN_236_CALLEES: &[usize] = &[0usize, 0usize, 7usize, 8usize, 14usize, 9usize, 16usize, 92usize, 1usize, 4usize, 8usize, 24usize, 19usize, 112usize, 4usize, 91usize, 14usize, 9usize, 129usize, 15usize, 95usize, 2usize];
const FN_237_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 4usize, 112usize, 5usize, 92usize, 6usize, 14usize, 11usize, 8usize, 13usize, 2usize, 10usize, 0usize, 10usize, 9usize, 8usize, 4usize, 115usize, 119usize];
const FN_238_CALLEES: &[usize] = &[0usize, 0usize, 10usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 10usize];
const FN_239_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 91usize, 24usize, 19usize, 112usize, 4usize, 12usize, 74usize, 0usize, 16usize, 92usize, 8usize, 10usize, 9usize, 14usize, 95usize];
const FN_240_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 16usize, 92usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 7usize, 8usize, 9usize, 14usize, 91usize, 14usize, 95usize, 3usize, 2usize, 8usize, 21usize];
const FN_241_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 16usize, 92usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 7usize, 8usize, 14usize, 9usize, 91usize, 14usize, 5usize, 4usize, 95usize, 71usize, 8usize, 15usize, 16usize];
const FN_242_CALLEES: &[usize] = &[0usize, 146usize, 4usize, 4usize];
const FN_243_CALLEES: &[usize] = &[0usize, 104usize, 5usize, 8usize, 28usize, 146usize, 4usize, 91usize, 14usize];
const FN_244_CALLEES: &[usize] = &[0usize, 7usize, 0usize, 4usize];
const FN_245_CALLEES: &[usize] = &[0usize, 104usize, 5usize, 8usize, 28usize, 146usize, 4usize, 91usize, 14usize];
const FN_246_CALLEES: &[usize] = &[0usize, 5usize, 8usize, 28usize, 125usize, 112usize, 4usize, 91usize, 8usize, 144usize, 14usize];
const FN_247_CALLEES: &[usize] = &[0usize, 125usize, 112usize, 91usize];
const FN_248_CALLEES: &[usize] = &[0usize, 1usize, 125usize, 24usize, 91usize];
const FN_249_CALLEES: &[usize] = &[0usize, 3usize, 112usize, 6usize, 1usize, 24usize, 0usize, 4usize, 2usize, 0usize];
const FN_250_CALLEES: &[usize] = &[0usize, 125usize, 2usize, 1usize, 0usize, 24usize, 4usize, 8usize, 10usize, 4usize, 127usize, 147usize, 148usize, 149usize, 0usize];
const FN_251_CALLEES: &[usize] = &[0usize, 125usize, 3usize, 0usize, 1usize, 0usize, 2usize, 24usize, 0usize, 4usize, 0usize, 8usize, 10usize, 4usize, 1usize, 4usize, 0usize];
const FN_252_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 146usize, 10usize, 91usize, 4usize, 92usize, 112usize, 145usize, 148usize, 150usize, 143usize];
const FN_253_CALLEES: &[usize] = &[0usize, 148usize, 72usize, 147usize, 4usize, 16usize, 125usize, 14usize, 95usize, 91usize, 92usize, 0usize];
const FN_254_CALLEES: &[usize] = &[0usize, 125usize, 4usize, 4usize, 72usize, 24usize, 127usize, 129usize, 7usize, 8usize, 92usize, 4usize];
const FN_255_CALLEES: &[usize] = &[0usize, 4usize, 7usize, 8usize, 24usize, 4usize, 92usize, 4usize];
const FN_256_CALLEES: &[usize] = &[0usize, 125usize, 147usize, 148usize, 149usize, 2usize, 1usize, 1usize, 5usize, 1usize];
const FN_257_CALLEES: &[usize] = &[0usize, 4usize];
const FN_258_CALLEES: &[usize] = &[0usize, 20usize, 91usize, 151usize, 0usize, 11usize, 2usize, 19usize, 125usize, 24usize, 9usize, 95usize];
const FN_259_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 1usize, 5usize, 91usize, 0usize, 4usize];
const FN_260_CALLEES: &[usize] = &[0usize, 4usize, 20usize, 16usize, 8usize, 24usize, 10usize, 145usize, 92usize, 4usize, 17usize, 14usize, 91usize, 72usize, 95usize, 10usize, 112usize, 146usize, 4usize, 1usize, 125usize, 5usize, 0usize, 1usize, 129usize, 28usize, 6usize, 7usize, 152usize, 5usize, 8usize, 144usize, 89usize, 29usize, 30usize, 2usize, 16usize];
const FN_261_CALLEES: &[usize] = &[0usize, 147usize, 148usize];
const FN_262_CALLEES: &[usize] = &[0usize, 147usize, 148usize];
const FN_263_CALLEES: &[usize] = &[0usize, 125usize];
const FN_264_CALLEES: &[usize] = &[0usize, 153usize, 125usize, 4usize, 4usize, 24usize, 81usize, 92usize, 147usize, 148usize];
const FN_265_CALLEES: &[usize] = &[0usize, 125usize, 153usize];
const FN_266_CALLEES: &[usize] = &[0usize, 125usize, 153usize];
const FN_267_CALLEES: &[usize] = &[0usize, 146usize, 4usize, 10usize, 10usize, 24usize, 145usize, 112usize, 125usize, 1usize];
const FN_268_CALLEES: &[usize] = &[0usize, 4usize, 7usize, 8usize, 24usize, 106usize, 92usize, 4usize];
const FN_269_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 146usize, 4usize, 108usize, 92usize, 10usize, 91usize, 4usize, 10usize, 10usize, 145usize, 72usize, 112usize, 117usize, 125usize, 1usize, 129usize];
const FN_270_CALLEES: &[usize] = &[0usize, 112usize, 72usize];
const FN_271_CALLEES: &[usize] = &[0usize, 125usize, 72usize, 116usize, 83usize, 103usize, 24usize, 1usize, 4usize, 16usize, 14usize, 95usize, 91usize, 1usize, 2usize, 147usize, 148usize, 1usize, 154usize, 10usize, 107usize, 112usize, 115usize, 119usize, 82usize, 80usize, 105usize, 0usize, 127usize, 145usize, 129usize, 4usize];
const FN_272_CALLEES: &[usize] = &[0usize, 125usize];
const FN_273_CALLEES: &[usize] = &[0usize, 125usize];
const FN_274_CALLEES: &[usize] = &[0usize, 125usize, 0usize, 0usize, 16usize];
const FN_275_CALLEES: &[usize] = &[0usize, 84usize, 0usize, 0usize, 16usize];
const FN_276_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 6usize, 0usize];
const FN_277_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 84usize, 0usize, 2usize];
const FN_278_CALLEES: &[usize] = &[0usize, 1usize, 6usize];
const FN_279_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_280_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_281_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_282_CALLEES: &[usize] = &[0usize, 148usize, 125usize, 147usize, 92usize];
const FN_283_CALLEES: &[usize] = &[0usize, 116usize, 129usize, 112usize, 74usize, 1usize, 0usize, 3usize, 2usize, 1usize, 0usize, 29usize, 92usize, 0usize, 3usize, 7usize, 2usize, 0usize, 4usize, 10usize, 0usize, 16usize];
const FN_284_CALLEES: &[usize] = &[0usize, 3usize, 125usize, 105usize, 0usize, 148usize, 1usize, 84usize, 2usize, 0usize, 73usize, 6usize, 82usize, 12usize, 0usize, 0usize, 0usize, 16usize, 0usize, 3usize, 1usize];
const FN_285_CALLEES: &[usize] = &[0usize, 3usize, 125usize, 0usize, 112usize, 1usize, 115usize, 119usize, 148usize, 0usize, 73usize, 84usize, 2usize, 6usize, 12usize, 10usize, 1usize, 0usize, 3usize, 0usize];
const FN_286_CALLEES: &[usize] = &[0usize, 112usize, 115usize, 119usize, 1usize, 0usize, 3usize, 125usize, 73usize, 0usize, 6usize, 148usize, 0usize, 114usize, 1usize, 4usize, 0usize, 0usize, 0usize, 84usize, 2usize, 82usize, 12usize, 0usize, 1usize, 0usize, 0usize, 0usize, 16usize, 3usize, 10usize, 11usize, 85usize, 24usize, 1usize];
const FN_287_CALLEES: &[usize] = &[0usize, 3usize, 125usize, 0usize, 73usize, 1usize, 0usize, 6usize, 92usize, 112usize, 0usize, 2usize, 12usize, 0usize, 3usize, 1usize, 24usize, 0usize];
const FN_288_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 145usize, 4usize];
const FN_289_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 145usize, 4usize];
const FN_290_CALLEES: &[usize] = &[0usize, 92usize, 1usize, 153usize, 1usize, 4usize, 1usize, 0usize, 6usize, 12usize, 0usize, 91usize, 154usize, 0usize];
const FN_291_CALLEES: &[usize] = &[0usize, 125usize, 129usize, 3usize, 0usize, 27usize, 16usize, 1usize, 0usize, 0usize, 1usize, 24usize, 1usize, 0usize, 4usize, 0usize, 8usize, 10usize, 4usize, 4usize, 7usize, 6usize, 91usize, 5usize, 2usize, 16usize, 3usize, 14usize, 95usize, 1usize, 0usize, 4usize, 112usize, 145usize, 0usize, 154usize, 1usize, 0usize, 0usize, 0usize, 0usize, 127usize, 7usize, 19usize, 92usize, 1usize, 86usize, 0usize, 6usize, 1usize, 73usize, 12usize, 2usize, 106usize, 10usize, 1usize, 109usize, 3usize, 5usize, 0usize, 1usize, 10usize];
const FN_292_CALLEES: &[usize] = &[0usize, 1usize, 125usize, 1usize, 3usize, 5usize, 0usize, 6usize, 4usize, 16usize, 91usize, 14usize, 10usize, 72usize, 0usize, 95usize];
const FN_293_CALLEES: &[usize] = &[0usize, 16usize, 14usize, 112usize, 1usize, 3usize, 5usize, 6usize, 0usize, 2usize, 72usize, 91usize, 1usize, 0usize, 4usize, 14usize, 95usize, 8usize, 24usize, 2usize, 4usize, 8usize, 145usize, 7usize, 4usize, 16usize];
const FN_294_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 16usize, 8usize, 24usize, 19usize, 112usize, 18usize, 14usize, 19usize, 95usize];
const FN_295_CALLEES: &[usize] = &[0usize, 87usize, 92usize, 79usize, 4usize, 16usize, 8usize, 24usize, 1usize, 1usize, 16usize, 4usize, 95usize];
const FN_296_CALLEES: &[usize] = &[0usize, 125usize, 24usize, 91usize, 72usize, 92usize, 1usize];
const FN_297_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 145usize, 4usize];
const FN_298_CALLEES: &[usize] = &[0usize, 125usize, 4usize, 1usize, 12usize, 0usize, 0usize];
const FN_299_CALLEES: &[usize] = &[0usize, 16usize, 10usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 9usize, 4usize, 92usize, 6usize, 5usize, 4usize, 10usize, 10usize, 0usize, 91usize, 0usize, 14usize, 1usize, 95usize];
const FN_300_CALLEES: &[usize] = &[0usize, 125usize, 1usize, 24usize, 91usize, 145usize, 72usize, 4usize, 16usize, 14usize, 95usize];
const FN_301_CALLEES: &[usize] = &[0usize, 91usize, 4usize, 8usize, 10usize, 4usize, 22usize, 147usize, 148usize, 143usize, 127usize];
const FN_302_CALLEES: &[usize] = &[0usize, 70usize];
const FN_303_CALLEES: &[usize] = &[91usize];
const FN_317_CALLEES: &[usize] = &[4usize];
const FN_349_CALLEES: &[usize] = &[91usize];
const FN_364_CALLEES: &[usize] = &[91usize];
const FN_365_CALLEES: &[usize] = &[91usize];
const FN_366_CALLEES: &[usize] = &[91usize];
const FN_367_CALLEES: &[usize] = &[91usize];
const FN_370_CALLEES: &[usize] = &[91usize];
const FN_380_CALLEES: &[usize] = &[4usize];
const FN_387_CALLEES: &[usize] = &[91usize];
const FN_390_CALLEES: &[usize] = &[134usize, 135usize];
const FN_396_CALLEES: &[usize] = &[91usize];
const FN_406_CALLEES: &[usize] = &[91usize];
const FN_408_CALLEES: &[usize] = &[4usize];
const FN_414_CALLEES: &[usize] = &[91usize];
const FN_415_CALLEES: &[usize] = &[91usize];
const FN_416_CALLEES: &[usize] = &[91usize];
const FN_417_CALLEES: &[usize] = &[91usize];
const FN_418_CALLEES: &[usize] = &[91usize];
const FN_419_CALLEES: &[usize] = &[153usize];
const FN_420_CALLEES: &[usize] = &[125usize, 112usize, 152usize];
const FN_424_CALLEES: &[usize] = &[91usize];
const FN_426_CALLEES: &[usize] = &[91usize];
const FN_427_CALLEES: &[usize] = &[91usize];
const FN_428_CALLEES: &[usize] = &[0usize, 91usize, 90usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_77db9a92ff7a, step: None, globals: &[], callees: FN_287_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_d1dfbfd0ecd5, step: None, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_982f38232e25, step: Some(ctb_wasm_sub_85899_83092_3::ChunkFns::f_982f38232e25_step), globals: &[], callees: FN_290_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_287f257ed76c, step: Some(ctb_wasm_sub_85899_84192_1::ChunkFns::f_287f257ed76c_step), globals: &[], callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e4ff2f79de87, step: None, globals: &[], callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_4::ChunkFns::f_3886006b0af0, step: Some(ctb_wasm_sub_85899_83092_4::ChunkFns::f_3886006b0af0_step), globals: &[], callees: FN_292_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e3c76975f3b3, step: None, globals: &[], callees: FN_205_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_84192::ChunkFns::f_3f11a748481b, step: None, globals: &[], callees: FN_291_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e0834b204aaf, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_f0416da1b6ea, step: None, globals: &[], callees: FN_251_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_5706b41859e8, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_5706b41859e8_step), globals: &[], callees: FN_249_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_65ed39f8da35, step: None, globals: &[], callees: FN_283_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_24af805284a2, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_24af805284a2_step), globals: &[], callees: FN_281_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3ffd74b46fe9, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_3ffd74b46fe9_step), globals: &[], callees: FN_280_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_5b23e5136797, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_5b23e5136797_step), globals: &[], callees: FN_279_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_006115e2f149, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_006115e2f149_step), globals: &[], callees: FN_244_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_cfb1f76c67ae, step: None, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_b27bc469d0b4, step: None, globals: &[], callees: FN_269_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_e091749f15a8, step: None, globals: &[], callees: FN_243_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_fd90bfcb4b9a, step: None, globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3416e7baa419, step: Some(ctb_wasm_sub_85899_83092_3::ChunkFns::f_3416e7baa419_step), globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_558dddc37a4a, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8ce24d35204b, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8ce24d35204b_step), globals: &[], callees: FN_271_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_c41548ff9f0a, step: None, globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_4::ChunkFns::f_66b6ef8364c9, step: Some(ctb_wasm_sub_85899_83092_4::ChunkFns::f_66b6ef8364c9_step), globals: &[], callees: FN_293_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_84192_2::ChunkFns::f_94f39cbba021, step: None, globals: &[], callees: FN_298_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2575dab4464c, step: None, globals: FN_77_GLOBALS, callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2d4bea653001, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_2d4bea653001_step), globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_bf20c03f463a, step: None, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_9552ca735322, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_b6d4ada8fbbe, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_1c77fda7c66b, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_e3fe5725efa3, step: Some(ctb_wasm_sub_85899_84192_1::ChunkFns::f_e3fe5725efa3_step), globals: &[], callees: FN_300_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_dd6cee8d519c, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_dd6cee8d519c_step), globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_064ea8b58b4a, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_064ea8b58b4a_step), globals: &[], callees: FN_277_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_4bde2032203a, step: None, globals: &[], callees: FN_216_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c3475e0185ef, step: None, globals: &[], callees: FN_12_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_354f0c2ef596, step: None, globals: &[], callees: FN_13_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cc1f4320ad2b, step: None, globals: &[], callees: FN_14_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_357e8a367fa4, step: None, globals: &[], callees: FN_15_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b_step), globals: &[], callees: FN_16_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5298e04d048e, step: None, globals: &[], callees: FN_17_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3f3436189a48, step: None, globals: &[], callees: FN_18_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d525914873d9, step: None, globals: &[], callees: FN_19_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_69dfafaa3e98, step: None, globals: &[], callees: FN_21_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cd530265b1d6, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cd530265b1d6_step), globals: &[], callees: FN_22_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7fda3c5d9aa4, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_7fda3c5d9aa4_step), globals: &[], callees: FN_23_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_12e6e450bd4f, step: None, globals: &[], callees: FN_24_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_537c9be479f8, step: None, globals: FN_25_GLOBALS, callees: FN_25_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4e7c496cb694, step: None, globals: FN_26_GLOBALS, callees: FN_26_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_27_GLOBALS, callees: FN_27_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_28_GLOBALS, callees: FN_28_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_29_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_30_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_31_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c51edd93354f, step: None, globals: &[], callees: FN_33_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_9663f9a026bd, step: None, globals: &[], callees: FN_34_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0da42f8f8995, step: None, globals: FN_35_GLOBALS, callees: FN_35_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0da42f8f8995, step: None, globals: FN_36_GLOBALS, callees: FN_36_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_43841176cf48, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_43841176cf48_step), globals: &[], callees: FN_37_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_43841176cf48, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_43841176cf48_step), globals: &[], callees: FN_38_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_9782f055a527, step: None, globals: &[], callees: FN_43_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73941fddd647, step: None, globals: FN_44_GLOBALS, callees: FN_44_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6be2424636c6, step: None, globals: &[], callees: FN_45_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4cc94ea0b07a, step: None, globals: &[], callees: FN_46_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_47_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_48_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_49_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_50_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_51_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_52_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_53_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_54_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_55_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2f89acb9f057, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_2f89acb9f057_step), globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_aed1277777ab, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c3475e0185ef, step: None, globals: &[], callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_354f0c2ef596, step: None, globals: &[], callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_65771b00fae0, step: None, globals: &[], callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_357e8a367fa4, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b_step), globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5298e04d048e, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612_step), globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612_step), globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612_step), globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c06aa065d7fb, step: None, globals: &[], callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e20e58a9b56e, step: None, globals: &[], callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_90f1d49bfaff, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_90f1d49bfaff_step), globals: FN_120_GLOBALS, callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_376a2c9a1981, step: None, globals: FN_121_GLOBALS, callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_122_GLOBALS, callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_123_GLOBALS, callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5c247a65eb22, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2157b05d0cf5, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_a88477485f0e, step: None, globals: &[], callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d3479f39fe98, step: None, globals: FN_132_GLOBALS, callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_35f6dd36a552, step: None, globals: FN_133_GLOBALS, callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_e633140ffeba, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_acba832c74f2, step: None, globals: FN_149_GLOBALS, callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_762236bf623a, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_762236bf623a_step), globals: &[], callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_364b1dbaee10, step: None, globals: &[], callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_544a7d6baff6, step: None, globals: &[], callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c3475e0185ef, step: None, globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_354f0c2ef596, step: None, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_017a9975513b, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_38523cae857f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_38523cae857f_step), globals: &[], callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8ecb732b3635, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_8ecb732b3635_step), globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_6e1e5a640697, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_6e1e5a640697_step), globals: FN_180_GLOBALS, callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0565e4414869, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_0565e4414869_step), globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_50506651af81, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_50506651af81_step), globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_8b65e7f8efcf, step: None, globals: &[], callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_05d695297584, step: None, globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e43f43288c7a, step: None, globals: FN_185_GLOBALS, callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0cc895eb398f, step: None, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_cc9f3ba29873, step: None, globals: &[], callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_00600916f445, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_00600916f445_step), globals: &[], callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_154f40bc80cb, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ccb2b153e0b3, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_81aaf577d58e, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_4e9d26accd13, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_6816ad7743d7, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_110ac9dd893f, step: None, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_1f000cdf9108, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_2::ChunkFns::f_8a167f8d9f8a, step: None, globals: &[], callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2cdce2d07fd3, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ab1422780d4d, step: None, globals: &[], callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa9ae9d855d5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3b12fc430d05, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e14bccc43fda, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2bb9498651a4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0260e27561b7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_50a8aa929a4e, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6b201c7793d9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7c60ad4fd591, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0135d9aa351d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_05275c674cef, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_17e7d6020573, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_415dac53efde, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ea9d9ce995ad, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d173a6c779a9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a30181a0bc37, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_09fe1e6a6bcf, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ab1422780d4d, step: None, globals: &[], callees: FN_380_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a30181a0bc37, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0f1d4d9c6614, step: None, globals: &[], callees: FN_390_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa9ae9d855d5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_01e089db3564, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4ee73c7c3de5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9a0ddc7cfae8, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa9ae9d855d5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cbd30f314254, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_32a0d4d3ef30, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_406_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ab1422780d4d, step: None, globals: &[], callees: FN_408_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_21fc3127218b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_364f639db195, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2695be77262d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa4006f5049a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_832b4bcc69ce, step: None, globals: &[], callees: FN_415_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_419_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1d94e8ff43de, step: None, globals: &[], callees: FN_420_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_424_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_875f59036c9b, step: None, globals: &[], callees: FN_42_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_8341680187b1, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_8341680187b1, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2769c1b37d92, step: None, globals: &[], callees: FN_297_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_84192::ChunkFns::f_d496764a35f5, step: None, globals: &[], callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2e7d1ac59962, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_2e7d1ac59962_step), globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_097fdb4aa362, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_39748ca72535, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_39748ca72535_step), globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0b31828900ec, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_0b31828900ec_step), globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e33a42c42d92, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_4ac91d9c5a03, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_28b83e2c20f4, step: None, globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_681d7bbd41ab, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_681d7bbd41ab_step), globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_418_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e696b6c06c6f, step: None, globals: &[], callees: FN_221_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_14c9154da46c, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_387_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_427_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_a78a7a894ab1, step: None, globals: &[], callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b5ca096f3c9a, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_b5ca096f3c9a_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2dfdce0dec87, step: None, globals: &[], callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_08da0b621310, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4fb2f5731acb, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2df7788a6161, step: None, globals: &[], callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_874dd732753d, step: None, globals: &[], callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_538c9d59abd0, step: None, globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_8a66666b8c44, step: None, globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_544186fccd95, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_992fae33d9ea, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_483a6e4d9e24, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ee7e74da04d2, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_cf3c25165537, step: None, globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_83b08e2eee60, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_e2f4a4ef16a6, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2f2daf28f1f3, step: None, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_48759f4dffc7, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_7402e46ed610, step: None, globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_9bf89b6bf414, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_3dea3a5e3b79, step: None, globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_7b8a4b8d2d83, step: None, globals: &[], callees: FN_299_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5d068ec32d21, step: None, globals: &[], callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b2cc7dbce0a7, step: None, globals: &[], callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_03890dcff509, step: None, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_12a5eba83aff, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_12a5eba83aff_step), globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_3794284d0240, step: None, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e96ea9dc193f, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_414_CALLEES },
];

static BOUND_SIG_P_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_3_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_4_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1683fe470e89, step: None, globals: FN_5_GLOBALS, callees: FN_5_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e9acc1e7e8a8, step: None, globals: FN_6_GLOBALS, callees: FN_6_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b7844aa46a78, step: None, globals: FN_7_GLOBALS, callees: FN_7_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cf7fca72e536, step: None, globals: FN_8_GLOBALS, callees: FN_8_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0de72da6e707, step: None, globals: FN_9_GLOBALS, callees: FN_9_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7d5da43ea591, step: None, globals: FN_11_GLOBALS, callees: FN_11_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_077ec8f1f8cf, step: None, globals: &[], callees: FN_32_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6f42153fd4a7, step: None, globals: &[], callees: FN_39_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_648567787d83, step: None, globals: &[], callees: FN_40_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8342713476ac, step: None, globals: &[], callees: FN_41_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f_step), globals: &[], callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_f3b2432207b6, step: None, globals: &[], callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_628a91205acb, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1549aea9d368, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_1549aea9d368_step), globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_65d9fe9a59f8, step: None, globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6b4a44e24877, step: None, globals: FN_64_GLOBALS, callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_69644f3d49cb, step: None, globals: &[], callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6ba7aca443fe, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0beae9795c32, step: None, globals: &[], callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_ccbf178e4e30, step: None, globals: &[], callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d511783b9e7e, step: None, globals: &[], callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_04249f4a045a, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_eebab286deb8, step: None, globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cb00f38725f0, step: None, globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_320175889d27, step: None, globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3a1d7e4c52ec, step: None, globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f_step), globals: &[], callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_dd8cba544858, step: None, globals: &[], callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727_step), globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e818defb9d7c, step: None, globals: FN_99_GLOBALS, callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_99ed01acf87b, step: None, globals: FN_100_GLOBALS, callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b00d8845b39a, step: None, globals: FN_101_GLOBALS, callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_43be9eb84c8c, step: None, globals: FN_102_GLOBALS, callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1683fe470e89, step: None, globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e9acc1e7e8a8, step: None, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b7844aa46a78, step: None, globals: FN_105_GLOBALS, callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_02a16ba77a23, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_02a16ba77a23_step), globals: FN_115_GLOBALS, callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_9ac1833b3c8b, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_9ac1833b3c8b_step), globals: FN_116_GLOBALS, callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_670a7cc0317f, step: None, globals: FN_117_GLOBALS, callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_077ec8f1f8cf, step: None, globals: &[], callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363_step), globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363_step), globals: &[], callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363_step), globals: &[], callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_f7ade99a13ff, step: None, globals: FN_137_GLOBALS, callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_1aa85230c927, step: None, globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3ac861ef9474, step: None, globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cf84e007e359, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_de6a2528be13, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c9a571edbe1f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c9a571edbe1f_step), globals: &[], callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7c588c8f2699, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_7c588c8f2699_step), globals: &[], callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_a0c4d6e38317, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_a0c4d6e38317_step), globals: &[], callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727_step), globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3f0c4f145627, step: None, globals: FN_158_GLOBALS, callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1fa6376f396a, step: None, globals: FN_159_GLOBALS, callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_de6708905a1c, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_de6708905a1c_step), globals: FN_160_GLOBALS, callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1_step), globals: FN_161_GLOBALS, callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be_step), globals: FN_162_GLOBALS, callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_639e4714cd6e, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_639e4714cd6e_step), globals: FN_163_GLOBALS, callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1_step), globals: FN_164_GLOBALS, callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be_step), globals: FN_165_GLOBALS, callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cbcfba845ae5, step: None, globals: FN_175_GLOBALS, callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_30cc389c0f84, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_30cc389c0f84_step), globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a82d411b4c2d, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_76503d988970, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_137a76fa0ea3, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_935263223d9f, step: None, globals: &[], callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_7009760eafe7, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_62d1a1f21a40, step: None, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_384c1748e79f, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_90e10156fd55, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_341437f1b216, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_05a03e4d82db, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_55c2957ccbd2, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_b4c073ba0967, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_b4b6571f4e27, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_b4b6571f4e27_step), globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_35556499b013, step: None, globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_d6afb4ea3629, step: None, globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_c2585e44e9b1, step: None, globals: &[], callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_8b0f21141b6f, step: None, globals: &[], callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_176f5cca0f71, step: None, globals: &[], callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d31648c695b2, step: None, globals: &[], callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0209bf5e4566, step: Some(ctb_wasm_sub_85899_83092_3::ChunkFns::f_0209bf5e4566_step), globals: &[], callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4b0d149022f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1bd693fbca57, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2e094e29f669, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_f89cc13f486e, step: None, globals: &[], callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4b5f67b4d34f, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_650d2dcfa171, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c88f7aec9f41, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c88f7aec9f41, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0109d1e70e2e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_0f5ba994fe97, step: None, globals: &[], callees: FN_259_CALLEES },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b61d7618895a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b2486a3e1acb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d5f23a9f3513, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_1_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_ea0e2f37f9be, step: None, globals: &[], callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_db654497aa66, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3273f57b5dbb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_39d533c81bb8, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4fb0cbf8bc7d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_30250a46708a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_16cfe89e68ec, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_88306156d19e, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_911072cb2118, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_73858123711b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4fb0cbf8bc7d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_426_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_82d4622b7870, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fef8878682fd, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_72aca109d1c6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_409dbcdd7d21, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f94216847da2, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a350a5ff52da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f704b5f5a7d7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ae6554e80190, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a350a5ff52da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_72aca109d1c6, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7f921a2e0bae, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cf5d3201a471, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cf5d3201a471_step), globals: &[], callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7c7facfd4f1b, step: None, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_f79c1b16319d, step: None, globals: FN_151_GLOBALS, callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4cd0b81bb519, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_4cd0b81bb519_step), globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2a0326e0e53a, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_2a0326e0e53a_step), globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_f8ad94c0c56e, step: None, globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a2cbc6a6adf, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7b290094a1d0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9a63145a4e81, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_416_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_417_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6ded545170db, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0683dc88b8af, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0683dc88b8af, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_1021edbb353f, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_1021edbb353f_step), globals: &[], callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a2b8a12efcb9, step: None, globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_1872fa47db22, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_1872fa47db22_step), globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_428_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_031f3de91df6, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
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
    sig_p_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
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
    (2229905u128, [0xe8, 0x49, 0x76, 0xad, 0x16, 0x0f, 0x52, 0x0e, 0x77, 0x41, 0x58, 0x44, 0x32, 0xfd, 0x0a, 0x04, 0x83, 0x14, 0x7d, 0x09, 0xdf, 0xf5, 0x32, 0x78, 0x42, 0x41, 0x93, 0x59, 0x0c, 0x71, 0x02, 0xdb]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_88792/f1681@l8589993409",
    accounting_version: 2u32,
    wasm_sha256: [0x37, 0x82, 0x6d, 0xaa, 0xc6, 0x68, 0xc1, 0x06, 0x7a, 0x81, 0x56, 0x62, 0xc6, 0xef, 0xd4, 0x99, 0x6e, 0x48, 0x85, 0x61, 0xc2, 0x09, 0xdd, 0xd2, 0x9b, 0xee, 0x47, 0x14, 0x17, 0xca, 0xdd, 0xae],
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
const FN_0_CALLEES: &[usize] = &[92usize];
const FN_1_CALLEES: &[usize] = &[0usize, 92usize];
const FN_2_CALLEES: &[usize] = &[0usize, 92usize];
const FN_3_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_4_CALLEES: &[usize] = &[0usize, 2usize, 92usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 4usize, 92usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 10usize, 92usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 11usize, 92usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 0usize, 92usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 12usize, 92usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 6usize, 1usize, 92usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 110usize, 3usize, 92usize];
const FN_12_CALLEES: &[usize] = &[0usize, 111usize];
const FN_13_CALLEES: &[usize] = &[0usize, 111usize];
const FN_14_CALLEES: &[usize] = &[0usize, 7usize, 8usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize, 93usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize, 93usize];
const FN_18_CALLEES: &[usize] = &[0usize, 0usize, 8usize, 92usize];
const FN_19_CALLEES: &[usize] = &[0usize, 1usize, 8usize, 92usize];
const FN_20_CALLEES: &[usize] = &[0usize, 2usize, 0usize, 3usize, 4usize, 1usize, 5usize, 92usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 6usize, 0usize, 92usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 7usize, 1usize, 5usize, 0usize, 9usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 111usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 92usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 92usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 92usize];
const FN_29_CALLEES: &[usize] = &[0usize, 2usize, 92usize];
const FN_30_CALLEES: &[usize] = &[0usize, 5usize, 92usize];
const FN_31_CALLEES: &[usize] = &[0usize, 7usize, 92usize];
const FN_32_CALLEES: &[usize] = &[0usize, 2usize, 92usize];
const FN_33_CALLEES: &[usize] = &[0usize, 112usize, 113usize, 1usize, 114usize, 0usize, 5usize, 92usize];
const FN_34_CALLEES: &[usize] = &[0usize, 112usize, 113usize, 0usize, 114usize, 1usize, 5usize, 92usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 115usize, 92usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 115usize, 92usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 116usize, 112usize, 19usize, 114usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 116usize, 112usize, 20usize, 114usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 7usize, 13usize, 117usize];
const FN_40_CALLEES: &[usize] = &[0usize, 7usize, 14usize, 117usize];
const FN_41_CALLEES: &[usize] = &[0usize, 15usize, 117usize];
const FN_42_CALLEES: &[usize] = &[0usize, 113usize, 0usize, 2usize, 114usize];
const FN_43_CALLEES: &[usize] = &[0usize, 113usize, 1usize, 5usize, 92usize, 114usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 111usize, 92usize, 2usize, 4usize, 8usize, 9usize, 110usize, 94usize, 2usize, 7usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 118usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 92usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 92usize];
const FN_47_CALLEES: &[usize] = &[0usize, 13usize, 93usize];
const FN_48_CALLEES: &[usize] = &[0usize, 14usize, 93usize];
const FN_49_CALLEES: &[usize] = &[0usize, 15usize, 93usize];
const FN_50_CALLEES: &[usize] = &[0usize, 27usize, 93usize];
const FN_51_CALLEES: &[usize] = &[0usize, 28usize, 93usize];
const FN_52_CALLEES: &[usize] = &[0usize, 28usize, 93usize];
const FN_53_CALLEES: &[usize] = &[0usize, 28usize, 93usize];
const FN_54_CALLEES: &[usize] = &[0usize, 21usize, 93usize];
const FN_55_CALLEES: &[usize] = &[0usize, 22usize, 93usize];
const FN_56_CALLEES: &[usize] = &[0usize, 92usize];
const FN_57_CALLEES: &[usize] = &[0usize, 92usize];
const FN_58_CALLEES: &[usize] = &[0usize, 0usize];
const FN_59_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 92usize];
const FN_60_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 92usize];
const FN_61_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_62_CALLEES: &[usize] = &[0usize, 14usize];
const FN_63_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 5usize];
const FN_64_GLOBALS: &[usize] = &[15usize];
const FN_64_CALLEES: &[usize] = &[0usize, 18usize, 10usize, 10usize];
const FN_65_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 5usize];
const FN_66_GLOBALS: &[usize] = &[15usize];
const FN_66_CALLEES: &[usize] = &[0usize, 20usize, 10usize, 10usize];
const FN_67_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 13usize, 9usize, 114usize, 119usize, 117usize, 120usize, 1usize, 4usize];
const FN_68_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 11usize, 13usize, 121usize, 0usize, 122usize, 113usize, 114usize, 2usize, 117usize, 13usize, 9usize, 119usize, 120usize, 20usize, 95usize, 123usize];
const FN_69_CALLEES: &[usize] = &[0usize, 0usize, 9usize, 0usize, 96usize];
const FN_70_CALLEES: &[usize] = &[0usize, 4usize, 6usize, 0usize, 9usize, 4usize, 5usize, 11usize, 13usize, 9usize, 0usize, 122usize, 2usize, 0usize, 96usize];
const FN_71_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 2usize, 92usize, 22usize, 124usize, 2usize, 4usize, 125usize, 126usize, 127usize, 128usize, 97usize, 1usize, 10usize, 0usize, 8usize, 19usize, 17usize, 112usize, 121usize, 117usize, 2usize, 12usize, 1usize, 5usize];
const FN_72_CALLEES: &[usize] = &[0usize, 4usize, 0usize, 16usize, 8usize, 22usize, 124usize, 2usize, 92usize, 14usize, 0usize, 129usize, 130usize, 10usize, 126usize, 127usize, 1usize, 5usize, 0usize, 93usize, 96usize];
const FN_73_CALLEES: &[usize] = &[0usize, 19usize, 112usize, 14usize, 92usize];
const FN_74_CALLEES: &[usize] = &[0usize, 25usize, 14usize, 92usize];
const FN_75_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 16usize, 14usize, 14usize, 8usize, 22usize, 97usize, 16usize, 19usize, 112usize, 4usize, 20usize, 96usize];
const FN_76_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 16usize, 14usize, 14usize, 19usize, 112usize, 96usize];
const FN_77_GLOBALS: &[usize] = &[8usize];
const FN_77_CALLEES: &[usize] = &[0usize, 111usize, 14usize, 15usize, 92usize, 16usize, 14usize, 17usize, 2usize, 10usize, 117usize, 15usize, 20usize, 5usize, 10usize, 10usize, 23usize, 96usize];
const FN_78_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_79_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_80_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 8usize, 3usize, 16usize, 14usize, 14usize, 2usize, 16usize, 5usize, 22usize, 128usize, 97usize, 117usize, 126usize, 123usize, 122usize, 10usize, 4usize, 96usize];
const FN_81_CALLEES: &[usize] = &[0usize, 19usize, 112usize];
const FN_82_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 8usize];
const FN_83_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 28usize, 0usize];
const FN_84_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 2usize, 92usize, 24usize, 19usize, 112usize, 4usize];
const FN_85_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 24usize, 19usize, 131usize, 92usize, 9usize, 4usize, 8usize, 112usize, 96usize, 7usize, 10usize, 11usize, 13usize];
const FN_86_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 10usize, 2usize, 92usize, 24usize, 19usize, 131usize, 0usize, 1usize, 16usize, 8usize, 112usize, 96usize, 9usize, 14usize];
const FN_87_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 10usize, 92usize, 24usize, 19usize, 131usize, 20usize, 93usize, 21usize, 112usize, 9usize, 8usize, 5usize, 4usize, 96usize, 113usize, 132usize, 114usize, 95usize, 13usize];
const FN_88_GLOBALS: &[usize] = &[8usize];
const FN_88_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 93usize, 92usize, 19usize, 2usize, 0usize, 17usize];
const FN_89_CALLEES: &[usize] = &[0usize, 4usize, 9usize, 24usize, 19usize, 131usize, 92usize, 4usize, 5usize, 93usize, 29usize, 7usize, 9usize, 8usize, 112usize, 5usize, 4usize, 96usize, 10usize, 113usize, 132usize, 114usize, 95usize, 123usize, 128usize, 122usize, 13usize, 126usize];
const FN_90_CALLEES: &[usize] = &[0usize, 22usize, 124usize, 125usize, 0usize, 9usize, 126usize, 127usize, 128usize, 2usize];
const FN_91_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 92usize, 1usize, 0usize, 133usize, 9usize, 22usize, 125usize, 0usize, 10usize, 134usize, 130usize, 17usize, 9usize, 0usize, 4usize, 129usize, 135usize, 124usize, 93usize, 96usize];
const FN_92_CALLEES: &[usize] = &[0usize, 92usize];
const FN_93_CALLEES: &[usize] = &[0usize, 92usize];
const FN_94_CALLEES: &[usize] = &[0usize, 0usize];
const FN_95_CALLEES: &[usize] = &[0usize, 3usize, 11usize];
const FN_96_CALLEES: &[usize] = &[0usize, 4usize, 11usize, 92usize];
const FN_97_CALLEES: &[usize] = &[0usize, 6usize, 3usize];
const FN_98_CALLEES: &[usize] = &[0usize, 92usize];
const FN_99_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_100_CALLEES: &[usize] = &[0usize, 2usize, 92usize];
const FN_101_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_101_CALLEES: &[usize] = &[0usize, 3usize, 6usize, 31usize, 92usize];
const FN_102_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_102_CALLEES: &[usize] = &[0usize, 33usize, 92usize, 32usize];
const FN_103_GLOBALS: &[usize] = &[1usize];
const FN_103_CALLEES: &[usize] = &[0usize, 3usize, 11usize, 4usize, 92usize];
const FN_104_GLOBALS: &[usize] = &[1usize];
const FN_104_CALLEES: &[usize] = &[0usize, 39usize, 93usize, 92usize, 6usize, 12usize, 18usize];
const FN_105_GLOBALS: &[usize] = &[1usize];
const FN_105_CALLEES: &[usize] = &[0usize, 4usize, 92usize];
const FN_106_GLOBALS: &[usize] = &[1usize];
const FN_106_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 10usize, 92usize];
const FN_107_GLOBALS: &[usize] = &[1usize];
const FN_107_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 11usize, 92usize];
const FN_108_CALLEES: &[usize] = &[0usize, 136usize];
const FN_109_CALLEES: &[usize] = &[0usize, 136usize];
const FN_110_CALLEES: &[usize] = &[0usize, 3usize, 13usize, 11usize, 8usize];
const FN_111_CALLEES: &[usize] = &[0usize, 42usize, 93usize];
const FN_112_CALLEES: &[usize] = &[0usize, 42usize];
const FN_113_CALLEES: &[usize] = &[0usize, 42usize, 93usize];
const FN_114_CALLEES: &[usize] = &[0usize, 32usize, 6usize, 31usize];
const FN_115_CALLEES: &[usize] = &[0usize, 32usize, 7usize, 31usize];
const FN_116_CALLEES: &[usize] = &[0usize, 32usize, 8usize, 31usize];
const FN_117_GLOBALS: &[usize] = &[16usize];
const FN_117_CALLEES: &[usize] = &[0usize, 47usize];
const FN_118_GLOBALS: &[usize] = &[8usize];
const FN_118_CALLEES: &[usize] = &[0usize, 33usize, 32usize, 7usize];
const FN_119_GLOBALS: &[usize] = &[19usize, 16usize, 1usize];
const FN_119_CALLEES: &[usize] = &[0usize, 136usize, 92usize, 44usize];
const FN_120_CALLEES: &[usize] = &[0usize, 46usize, 3usize, 11usize, 12usize, 6usize];
const FN_121_CALLEES: &[usize] = &[0usize, 47usize, 3usize, 11usize, 12usize, 6usize];
const FN_122_GLOBALS: &[usize] = &[16usize];
const FN_122_CALLEES: &[usize] = &[0usize, 136usize, 45usize, 11usize, 93usize, 8usize, 33usize, 137usize, 0usize, 3usize];
const FN_123_GLOBALS: &[usize] = &[16usize, 19usize, 18usize];
const FN_123_CALLEES: &[usize] = &[0usize, 136usize, 93usize];
const FN_124_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_124_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 92usize];
const FN_125_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_125_CALLEES: &[usize] = &[0usize, 50usize, 47usize, 92usize];
const FN_126_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 51usize, 48usize, 92usize];
const FN_127_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize, 1usize];
const FN_127_CALLEES: &[usize] = &[0usize, 136usize, 92usize, 45usize, 26usize, 31usize, 33usize, 137usize, 44usize];
const FN_128_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize];
const FN_128_CALLEES: &[usize] = &[0usize, 136usize, 92usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_129_CALLEES: &[usize] = &[0usize, 57usize, 93usize, 33usize, 92usize, 46usize, 47usize];
const FN_130_CALLEES: &[usize] = &[0usize, 2usize, 92usize];
const FN_131_CALLEES: &[usize] = &[0usize, 5usize, 92usize];
const FN_132_CALLEES: &[usize] = &[0usize, 7usize, 92usize];
const FN_133_CALLEES: &[usize] = &[0usize, 2usize, 92usize];
const FN_134_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_134_CALLEES: &[usize] = &[0usize, 115usize, 92usize, 32usize, 19usize, 31usize];
const FN_135_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_135_CALLEES: &[usize] = &[0usize, 115usize, 92usize, 112usize, 3usize, 113usize, 0usize, 114usize, 1usize, 5usize, 2usize, 4usize];
const FN_136_CALLEES: &[usize] = &[0usize, 32usize, 9usize];
const FN_137_CALLEES: &[usize] = &[0usize, 32usize, 10usize];
const FN_138_CALLEES: &[usize] = &[0usize, 32usize, 11usize];
const FN_139_GLOBALS: &[usize] = &[19usize];
const FN_139_CALLEES: &[usize] = &[0usize, 136usize];
const FN_140_CALLEES: &[usize] = &[0usize, 46usize, 93usize];
const FN_141_CALLEES: &[usize] = &[0usize, 53usize, 93usize];
const FN_142_CALLEES: &[usize] = &[0usize, 54usize, 93usize];
const FN_143_CALLEES: &[usize] = &[0usize, 55usize, 93usize];
const FN_144_CALLEES: &[usize] = &[0usize, 56usize, 93usize];
const FN_145_CALLEES: &[usize] = &[0usize, 52usize, 93usize, 57usize];
const FN_146_CALLEES: &[usize] = &[0usize, 57usize, 93usize];
const FN_147_CALLEES: &[usize] = &[0usize, 58usize, 93usize];
const FN_148_CALLEES: &[usize] = &[0usize, 62usize, 93usize];
const FN_149_CALLEES: &[usize] = &[0usize, 63usize, 93usize];
const FN_150_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 10usize, 25usize, 112usize, 4usize, 1usize];
const FN_151_GLOBALS: &[usize] = &[21usize];
const FN_151_CALLEES: &[usize] = &[0usize, 53usize, 4usize, 4usize, 92usize];
const FN_152_CALLEES: &[usize] = &[0usize, 4usize, 4usize];
const FN_153_GLOBALS: &[usize] = &[21usize];
const FN_153_CALLEES: &[usize] = &[0usize, 4usize, 2usize, 10usize, 0usize, 112usize, 92usize];
const FN_154_GLOBALS: &[usize] = &[21usize];
const FN_154_CALLEES: &[usize] = &[0usize, 112usize, 92usize];
const FN_155_CALLEES: &[usize] = &[0usize, 97usize, 55usize];
const FN_156_CALLEES: &[usize] = &[0usize, 2usize, 10usize, 0usize, 92usize, 73usize];
const FN_157_CALLEES: &[usize] = &[0usize, 45usize, 57usize, 33usize, 73usize];
const FN_158_CALLEES: &[usize] = &[0usize, 11usize, 4usize, 1usize, 5usize, 73usize, 1usize];
const FN_159_CALLEES: &[usize] = &[0usize, 6usize, 6usize];
const FN_160_GLOBALS: &[usize] = &[8usize];
const FN_160_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 92usize, 25usize, 1usize, 1usize, 5usize, 0usize];
const FN_161_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_161_CALLEES: &[usize] = &[0usize, 92usize, 60usize];
const FN_162_GLOBALS: &[usize] = &[16usize, 1usize, 19usize];
const FN_162_CALLEES: &[usize] = &[0usize, 60usize, 93usize, 92usize, 0usize, 111usize, 37usize, 46usize];
const FN_163_GLOBALS: &[usize] = &[1usize];
const FN_163_CALLEES: &[usize] = &[0usize, 61usize, 93usize, 92usize, 2usize];
const FN_164_GLOBALS: &[usize] = &[1usize];
const FN_164_CALLEES: &[usize] = &[0usize, 61usize, 93usize, 92usize, 3usize];
const FN_165_GLOBALS: &[usize] = &[1usize];
const FN_165_CALLEES: &[usize] = &[0usize, 61usize, 93usize, 92usize, 4usize];
const FN_166_GLOBALS: &[usize] = &[1usize];
const FN_166_CALLEES: &[usize] = &[0usize, 62usize, 93usize, 92usize, 39usize];
const FN_167_GLOBALS: &[usize] = &[1usize];
const FN_167_CALLEES: &[usize] = &[0usize, 62usize, 93usize, 92usize, 40usize];
const FN_168_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 4usize, 17usize, 2usize, 5usize, 8usize, 23usize, 1usize, 1usize, 2usize, 10usize, 1usize, 0usize, 7usize, 15usize, 96usize, 73usize];
const FN_169_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 10usize, 10usize, 25usize, 113usize, 132usize];
const FN_170_CALLEES: &[usize] = &[0usize, 137usize, 75usize, 98usize];
const FN_171_CALLEES: &[usize] = &[0usize, 138usize];
const FN_172_CALLEES: &[usize] = &[0usize, 138usize];
const FN_173_CALLEES: &[usize] = &[0usize, 76usize, 141usize];
const FN_174_CALLEES: &[usize] = &[0usize, 76usize, 142usize];
const FN_175_CALLEES: &[usize] = &[0usize, 76usize, 143usize];
const FN_176_CALLEES: &[usize] = &[0usize, 76usize, 110usize];
const FN_177_GLOBALS: &[usize] = &[21usize];
const FN_177_CALLEES: &[usize] = &[0usize, 54usize, 93usize, 92usize];
const FN_178_CALLEES: &[usize] = &[0usize, 92usize];
const FN_179_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 4usize, 17usize, 8usize, 25usize, 1usize, 2usize, 10usize, 15usize, 0usize, 7usize, 96usize];
const FN_180_CALLEES: &[usize] = &[0usize, 4usize, 17usize, 8usize, 25usize, 1usize, 4usize, 9usize, 10usize, 10usize, 15usize, 96usize, 53usize];
const FN_181_CALLEES: &[usize] = &[0usize, 4usize, 4usize, 92usize, 4usize, 26usize, 8usize, 25usize, 1usize, 23usize, 3usize, 2usize, 10usize, 1usize, 0usize, 96usize, 53usize];
const FN_182_GLOBALS: &[usize] = &[21usize];
const FN_182_CALLEES: &[usize] = &[0usize, 139usize, 83usize, 73usize, 75usize, 144usize, 143usize, 84usize];
const FN_183_CALLEES: &[usize] = &[0usize, 68usize, 86usize];
const FN_184_CALLEES: &[usize] = &[0usize, 137usize, 85usize, 73usize];
const FN_185_CALLEES: &[usize] = &[0usize, 4usize, 23usize, 131usize, 10usize, 10usize, 25usize, 132usize, 113usize];
const FN_186_CALLEES: &[usize] = &[0usize, 75usize, 141usize, 92usize, 144usize, 4usize, 4usize, 25usize, 1usize, 26usize, 10usize, 10usize, 1usize, 5usize, 8usize, 10usize, 1usize, 9usize, 96usize, 53usize, 4usize, 99usize, 114usize, 3usize, 0usize, 2usize, 145usize, 116usize, 5usize, 23usize, 146usize, 147usize, 89usize, 8usize, 9usize];
const FN_187_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_187_CALLEES: &[usize] = &[0usize, 54usize, 92usize, 90usize, 137usize, 73usize];
const FN_188_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_188_CALLEES: &[usize] = &[0usize, 54usize, 92usize, 90usize, 73usize];
const FN_189_CALLEES: &[usize] = &[0usize, 92usize, 93usize, 69usize, 86usize, 92usize];
const FN_190_CALLEES: &[usize] = &[0usize, 4usize, 10usize, 90usize, 73usize];
const FN_191_CALLEES: &[usize] = &[0usize];
const FN_192_CALLEES: &[usize] = &[0usize];
const FN_193_CALLEES: &[usize] = &[0usize];
const FN_194_CALLEES: &[usize] = &[0usize];
const FN_195_CALLEES: &[usize] = &[0usize, 54usize, 93usize];
const FN_196_CALLEES: &[usize] = &[0usize, 91usize, 93usize];
const FN_197_CALLEES: &[usize] = &[0usize, 92usize, 93usize];
const FN_198_CALLEES: &[usize] = &[0usize, 92usize, 93usize];
const FN_199_CALLEES: &[usize] = &[0usize, 93usize, 93usize];
const FN_200_CALLEES: &[usize] = &[0usize, 24usize, 93usize, 89usize, 23usize];
const FN_201_CALLEES: &[usize] = &[0usize, 2usize];
const FN_202_CALLEES: &[usize] = &[0usize, 2usize];
const FN_203_CALLEES: &[usize] = &[0usize, 0usize, 92usize];
const FN_204_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_205_CALLEES: &[usize] = &[0usize, 92usize];
const FN_206_CALLEES: &[usize] = &[0usize, 92usize];
const FN_207_CALLEES: &[usize] = &[0usize, 92usize];
const FN_208_CALLEES: &[usize] = &[0usize, 0usize, 92usize, 1usize, 0usize];
const FN_209_CALLEES: &[usize] = &[0usize, 92usize, 1usize];
const FN_210_CALLEES: &[usize] = &[0usize, 14usize, 14usize];
const FN_211_CALLEES: &[usize] = &[0usize, 15usize, 14usize];
const FN_212_CALLEES: &[usize] = &[0usize, 1usize];
const FN_213_CALLEES: &[usize] = &[0usize, 25usize, 16usize];
const FN_214_CALLEES: &[usize] = &[0usize, 38usize, 16usize];
const FN_215_CALLEES: &[usize] = &[0usize, 26usize, 16usize];
const FN_216_CALLEES: &[usize] = &[0usize, 4usize, 6usize];
const FN_217_CALLEES: &[usize] = &[0usize, 2usize, 16usize];
const FN_218_CALLEES: &[usize] = &[0usize, 1usize, 16usize];
const FN_219_CALLEES: &[usize] = &[0usize, 4usize, 92usize, 9usize, 10usize, 9usize, 11usize, 148usize, 13usize, 8usize, 5usize, 10usize, 27usize, 96usize];
const FN_220_CALLEES: &[usize] = &[0usize, 5usize, 4usize, 0usize, 92usize, 8usize, 149usize];
const FN_221_CALLEES: &[usize] = &[0usize, 9usize, 4usize, 8usize, 10usize, 13usize, 24usize, 2usize, 11usize, 0usize, 4usize, 96usize];
const FN_222_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 4usize, 8usize, 10usize, 14usize, 24usize, 39usize, 16usize, 4usize];
const FN_223_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 131usize, 4usize];
const FN_224_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 92usize];
const FN_225_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 0usize, 92usize, 4usize, 2usize, 93usize];
const FN_226_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 93usize, 4usize, 4usize, 92usize];
const FN_227_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 9usize, 0usize, 92usize, 2usize, 93usize];
const FN_228_CALLEES: &[usize] = &[0usize, 1usize, 5usize, 93usize, 131usize, 29usize, 7usize, 92usize];
const FN_229_CALLEES: &[usize] = &[0usize, 0usize, 4usize, 9usize, 24usize, 21usize, 131usize, 4usize, 1usize, 8usize, 19usize, 112usize, 16usize, 93usize, 4usize, 4usize, 14usize, 5usize, 96usize, 92usize];
const FN_230_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 20usize, 19usize, 112usize, 115usize, 119usize];
const FN_231_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 10usize, 10usize, 14usize];
const FN_232_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 4usize, 20usize, 21usize, 112usize, 72usize, 92usize, 19usize, 0usize, 1usize, 8usize, 11usize, 2usize, 16usize, 93usize, 14usize, 96usize, 10usize];
const FN_233_CALLEES: &[usize] = &[0usize, 92usize, 150usize];
const FN_234_CALLEES: &[usize] = &[0usize, 112usize, 115usize, 119usize];
const FN_235_CALLEES: &[usize] = &[0usize, 115usize, 119usize, 112usize];
const FN_236_CALLEES: &[usize] = &[0usize, 112usize];
const FN_237_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 4usize, 112usize, 92usize, 1usize, 5usize, 93usize, 147usize, 0usize, 1usize, 0usize, 6usize, 4usize, 4usize, 9usize, 76usize, 14usize, 16usize, 14usize, 96usize, 11usize, 8usize, 13usize, 2usize, 10usize, 0usize, 10usize, 10usize, 8usize, 16usize, 2usize, 77usize, 78usize, 79usize, 5usize, 131usize, 72usize];
const FN_238_CALLEES: &[usize] = &[0usize, 0usize, 7usize, 8usize, 14usize, 9usize, 16usize, 93usize, 1usize, 4usize, 8usize, 24usize, 19usize, 112usize, 4usize, 92usize, 14usize, 9usize, 131usize, 15usize, 96usize, 2usize];
const FN_239_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 24usize, 19usize, 4usize, 112usize, 5usize, 93usize, 6usize, 14usize, 11usize, 8usize, 13usize, 2usize, 10usize, 0usize, 10usize, 9usize, 8usize, 4usize, 115usize, 119usize];
const FN_240_CALLEES: &[usize] = &[0usize, 0usize, 10usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 10usize];
const FN_241_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 92usize, 24usize, 19usize, 112usize, 4usize, 12usize, 75usize, 0usize, 16usize, 93usize, 8usize, 10usize, 9usize, 14usize, 96usize];
const FN_242_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 16usize, 93usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 7usize, 8usize, 9usize, 14usize, 92usize, 14usize, 96usize, 3usize, 2usize, 8usize, 21usize];
const FN_243_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 16usize, 93usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 7usize, 8usize, 14usize, 9usize, 92usize, 14usize, 5usize, 4usize, 96usize, 72usize, 8usize, 15usize, 16usize];
const FN_244_CALLEES: &[usize] = &[0usize, 151usize, 4usize, 4usize];
const FN_245_CALLEES: &[usize] = &[0usize, 104usize, 5usize, 8usize, 28usize, 151usize, 4usize, 92usize, 14usize];
const FN_246_CALLEES: &[usize] = &[0usize, 7usize, 0usize, 4usize];
const FN_247_CALLEES: &[usize] = &[0usize, 104usize, 5usize, 8usize, 28usize, 151usize, 4usize, 92usize, 14usize];
const FN_248_CALLEES: &[usize] = &[0usize, 5usize, 8usize, 28usize, 125usize, 112usize, 4usize, 92usize, 8usize, 149usize, 14usize];
const FN_249_CALLEES: &[usize] = &[0usize, 125usize, 112usize, 92usize];
const FN_250_CALLEES: &[usize] = &[0usize, 1usize, 125usize, 24usize, 92usize];
const FN_251_CALLEES: &[usize] = &[0usize, 3usize, 112usize, 6usize, 1usize, 24usize, 0usize, 4usize, 2usize, 0usize];
const FN_252_CALLEES: &[usize] = &[0usize, 125usize, 2usize, 1usize, 0usize, 24usize, 4usize, 8usize, 10usize, 4usize, 127usize, 129usize, 130usize, 152usize, 0usize];
const FN_253_CALLEES: &[usize] = &[0usize, 125usize, 3usize, 0usize, 1usize, 0usize, 2usize, 24usize, 0usize, 4usize, 0usize, 8usize, 10usize, 4usize, 1usize, 4usize, 0usize];
const FN_254_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 151usize, 10usize, 92usize, 4usize, 93usize, 112usize, 150usize, 130usize, 135usize, 148usize];
const FN_255_CALLEES: &[usize] = &[0usize, 130usize, 73usize, 129usize, 4usize, 16usize, 125usize, 14usize, 96usize, 92usize, 93usize, 0usize];
const FN_256_CALLEES: &[usize] = &[0usize, 125usize, 4usize, 4usize, 73usize, 24usize, 127usize, 131usize, 7usize, 8usize, 93usize, 4usize];
const FN_257_CALLEES: &[usize] = &[0usize, 4usize, 7usize, 8usize, 24usize, 4usize, 93usize, 4usize];
const FN_258_CALLEES: &[usize] = &[0usize, 125usize, 129usize, 130usize, 152usize, 2usize, 1usize, 1usize, 5usize, 1usize];
const FN_259_CALLEES: &[usize] = &[0usize, 4usize];
const FN_260_CALLEES: &[usize] = &[0usize, 20usize, 92usize, 153usize, 0usize, 11usize, 2usize, 19usize, 125usize, 24usize, 9usize, 96usize];
const FN_261_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 1usize, 5usize, 92usize, 0usize, 4usize];
const FN_262_CALLEES: &[usize] = &[0usize, 4usize, 20usize, 16usize, 8usize, 24usize, 10usize, 150usize, 93usize, 4usize, 18usize, 14usize, 92usize, 73usize, 96usize, 10usize, 112usize, 151usize, 4usize, 1usize, 125usize, 5usize, 0usize, 1usize, 131usize, 28usize, 6usize, 7usize, 154usize, 5usize, 8usize, 149usize, 90usize, 29usize, 30usize, 2usize, 16usize];
const FN_263_CALLEES: &[usize] = &[0usize, 129usize, 130usize];
const FN_264_CALLEES: &[usize] = &[0usize, 129usize, 130usize];
const FN_265_CALLEES: &[usize] = &[0usize, 125usize];
const FN_266_CALLEES: &[usize] = &[0usize, 155usize, 125usize, 4usize, 4usize, 24usize, 82usize, 93usize, 129usize, 130usize];
const FN_267_CALLEES: &[usize] = &[0usize, 125usize, 155usize];
const FN_268_CALLEES: &[usize] = &[0usize, 125usize, 155usize];
const FN_269_CALLEES: &[usize] = &[0usize, 151usize, 4usize, 10usize, 10usize, 24usize, 150usize, 112usize, 125usize, 1usize];
const FN_270_CALLEES: &[usize] = &[0usize, 4usize, 7usize, 8usize, 24usize, 106usize, 93usize, 4usize];
const FN_271_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 151usize, 4usize, 108usize, 93usize, 10usize, 92usize, 4usize, 10usize, 10usize, 150usize, 73usize, 112usize, 117usize, 125usize, 1usize, 131usize];
const FN_272_CALLEES: &[usize] = &[0usize, 112usize, 73usize];
const FN_273_CALLEES: &[usize] = &[0usize, 125usize, 73usize, 116usize, 84usize, 103usize, 24usize, 1usize, 4usize, 16usize, 14usize, 96usize, 92usize, 1usize, 2usize, 129usize, 130usize, 1usize, 156usize, 10usize, 107usize, 112usize, 115usize, 119usize, 83usize, 81usize, 105usize, 0usize, 127usize, 150usize, 131usize, 4usize];
const FN_274_CALLEES: &[usize] = &[0usize, 125usize];
const FN_275_CALLEES: &[usize] = &[0usize, 125usize];
const FN_276_CALLEES: &[usize] = &[0usize, 125usize, 0usize, 0usize, 16usize];
const FN_277_CALLEES: &[usize] = &[0usize, 85usize, 0usize, 0usize, 16usize];
const FN_278_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 6usize, 0usize];
const FN_279_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 85usize, 0usize, 2usize];
const FN_280_CALLEES: &[usize] = &[0usize, 1usize, 6usize];
const FN_281_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_282_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_283_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_284_CALLEES: &[usize] = &[0usize, 130usize, 125usize, 129usize, 93usize];
const FN_285_CALLEES: &[usize] = &[0usize, 116usize, 131usize, 112usize, 74usize, 1usize, 0usize, 3usize, 2usize, 1usize, 0usize, 29usize, 93usize, 0usize, 3usize, 7usize, 2usize, 0usize, 4usize, 10usize, 0usize, 16usize];
const FN_286_CALLEES: &[usize] = &[0usize, 3usize, 125usize, 105usize, 0usize, 130usize, 1usize, 85usize, 2usize, 0usize, 74usize, 6usize, 83usize, 12usize, 0usize, 0usize, 0usize, 16usize, 0usize, 3usize, 1usize];
const FN_287_CALLEES: &[usize] = &[0usize, 3usize, 125usize, 0usize, 112usize, 1usize, 115usize, 119usize, 130usize, 0usize, 74usize, 85usize, 2usize, 6usize, 12usize, 10usize, 1usize, 0usize, 3usize, 0usize];
const FN_288_CALLEES: &[usize] = &[0usize, 112usize, 115usize, 119usize, 1usize, 0usize, 3usize, 125usize, 74usize, 0usize, 6usize, 130usize, 0usize, 114usize, 1usize, 4usize, 0usize, 0usize, 0usize, 85usize, 2usize, 83usize, 12usize, 0usize, 1usize, 0usize, 0usize, 0usize, 16usize, 3usize, 10usize, 11usize, 86usize, 24usize, 1usize];
const FN_289_CALLEES: &[usize] = &[0usize, 3usize, 125usize, 0usize, 74usize, 1usize, 0usize, 6usize, 93usize, 112usize, 0usize, 2usize, 12usize, 0usize, 3usize, 1usize, 24usize, 0usize];
const FN_290_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 150usize, 4usize];
const FN_291_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 150usize, 4usize];
const FN_292_CALLEES: &[usize] = &[0usize, 93usize, 1usize, 155usize, 1usize, 4usize, 1usize, 0usize, 6usize, 12usize, 0usize, 92usize, 156usize, 0usize];
const FN_293_CALLEES: &[usize] = &[0usize, 125usize, 131usize, 3usize, 0usize, 27usize, 16usize, 1usize, 0usize, 0usize, 1usize, 24usize, 1usize, 0usize, 4usize, 0usize, 8usize, 10usize, 4usize, 4usize, 7usize, 6usize, 92usize, 5usize, 2usize, 16usize, 3usize, 14usize, 96usize, 1usize, 0usize, 4usize, 112usize, 150usize, 0usize, 156usize, 1usize, 0usize, 0usize, 0usize, 0usize, 127usize, 7usize, 19usize, 93usize, 1usize, 87usize, 0usize, 6usize, 1usize, 74usize, 12usize, 2usize, 106usize, 10usize, 1usize, 109usize, 3usize, 5usize, 0usize, 1usize, 10usize];
const FN_294_CALLEES: &[usize] = &[0usize, 1usize, 125usize, 1usize, 3usize, 5usize, 0usize, 6usize, 4usize, 16usize, 92usize, 14usize, 10usize, 73usize, 0usize, 96usize];
const FN_295_CALLEES: &[usize] = &[0usize, 16usize, 14usize, 112usize, 1usize, 3usize, 5usize, 6usize, 0usize, 2usize, 73usize, 92usize, 1usize, 0usize, 4usize, 14usize, 96usize, 8usize, 24usize, 2usize, 4usize, 8usize, 150usize, 7usize, 4usize, 16usize];
const FN_296_CALLEES: &[usize] = &[0usize, 1usize, 4usize, 9usize, 16usize, 8usize, 24usize, 19usize, 112usize, 18usize, 14usize, 19usize, 96usize];
const FN_297_CALLEES: &[usize] = &[0usize, 88usize, 93usize, 80usize, 4usize, 16usize, 8usize, 24usize, 1usize, 2usize, 16usize, 4usize, 96usize];
const FN_298_CALLEES: &[usize] = &[0usize, 125usize, 24usize, 92usize, 73usize, 93usize, 1usize];
const FN_299_CALLEES: &[usize] = &[0usize, 4usize, 8usize, 24usize, 150usize, 4usize];
const FN_300_CALLEES: &[usize] = &[0usize, 125usize, 4usize, 1usize, 12usize, 0usize, 0usize];
const FN_301_CALLEES: &[usize] = &[0usize, 16usize, 10usize, 1usize, 4usize, 9usize, 24usize, 19usize, 112usize, 4usize, 9usize, 4usize, 93usize, 6usize, 5usize, 4usize, 10usize, 10usize, 0usize, 92usize, 0usize, 14usize, 1usize, 96usize];
const FN_302_CALLEES: &[usize] = &[0usize, 125usize, 1usize, 24usize, 92usize, 150usize, 73usize, 4usize, 16usize, 14usize, 96usize];
const FN_303_CALLEES: &[usize] = &[0usize, 92usize, 4usize, 8usize, 10usize, 4usize, 22usize, 129usize, 130usize, 148usize, 127usize];
const FN_304_CALLEES: &[usize] = &[0usize, 71usize];
const FN_305_CALLEES: &[usize] = &[92usize];
const FN_319_CALLEES: &[usize] = &[4usize];
const FN_351_CALLEES: &[usize] = &[92usize];
const FN_366_CALLEES: &[usize] = &[92usize];
const FN_367_CALLEES: &[usize] = &[92usize];
const FN_370_CALLEES: &[usize] = &[92usize];
const FN_371_CALLEES: &[usize] = &[92usize];
const FN_374_CALLEES: &[usize] = &[92usize];
const FN_378_CALLEES: &[usize] = &[92usize];
const FN_381_CALLEES: &[usize] = &[92usize];
const FN_389_CALLEES: &[usize] = &[4usize];
const FN_396_CALLEES: &[usize] = &[92usize];
const FN_399_CALLEES: &[usize] = &[139usize, 140usize];
const FN_405_CALLEES: &[usize] = &[92usize];
const FN_415_CALLEES: &[usize] = &[92usize];
const FN_417_CALLEES: &[usize] = &[4usize];
const FN_420_CALLEES: &[usize] = &[92usize];
const FN_421_CALLEES: &[usize] = &[92usize];
const FN_422_CALLEES: &[usize] = &[92usize];
const FN_423_CALLEES: &[usize] = &[92usize];
const FN_424_CALLEES: &[usize] = &[92usize];
const FN_425_CALLEES: &[usize] = &[155usize];
const FN_426_CALLEES: &[usize] = &[125usize, 112usize, 154usize];
const FN_430_CALLEES: &[usize] = &[92usize];
const FN_432_CALLEES: &[usize] = &[92usize];
const FN_433_CALLEES: &[usize] = &[92usize];
const FN_434_CALLEES: &[usize] = &[0usize, 92usize, 91usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_77db9a92ff7a, step: None, globals: &[], callees: FN_289_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_d1dfbfd0ecd5, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_982f38232e25, step: Some(ctb_wasm_sub_85899_83092_3::ChunkFns::f_982f38232e25_step), globals: &[], callees: FN_292_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_287f257ed76c, step: Some(ctb_wasm_sub_85899_84192_1::ChunkFns::f_287f257ed76c_step), globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e4ff2f79de87, step: None, globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_4::ChunkFns::f_3886006b0af0, step: Some(ctb_wasm_sub_85899_83092_4::ChunkFns::f_3886006b0af0_step), globals: &[], callees: FN_294_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e3c76975f3b3, step: None, globals: &[], callees: FN_207_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_84192::ChunkFns::f_3f11a748481b, step: None, globals: &[], callees: FN_293_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e0834b204aaf, step: None, globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_f0416da1b6ea, step: None, globals: &[], callees: FN_253_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_5706b41859e8, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_5706b41859e8_step), globals: &[], callees: FN_251_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_65ed39f8da35, step: None, globals: &[], callees: FN_285_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_24af805284a2, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_24af805284a2_step), globals: &[], callees: FN_283_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3ffd74b46fe9, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_3ffd74b46fe9_step), globals: &[], callees: FN_282_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_5b23e5136797, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_5b23e5136797_step), globals: &[], callees: FN_281_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_006115e2f149, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_006115e2f149_step), globals: &[], callees: FN_246_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_cfb1f76c67ae, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_b27bc469d0b4, step: None, globals: &[], callees: FN_271_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_e091749f15a8, step: None, globals: &[], callees: FN_245_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_fd90bfcb4b9a, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3416e7baa419, step: Some(ctb_wasm_sub_85899_83092_3::ChunkFns::f_3416e7baa419_step), globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_558dddc37a4a, step: None, globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8ce24d35204b, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8ce24d35204b_step), globals: &[], callees: FN_273_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_c41548ff9f0a, step: None, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_4::ChunkFns::f_66b6ef8364c9, step: Some(ctb_wasm_sub_85899_83092_4::ChunkFns::f_66b6ef8364c9_step), globals: &[], callees: FN_295_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_84192_2::ChunkFns::f_94f39cbba021, step: None, globals: &[], callees: FN_300_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2575dab4464c, step: None, globals: FN_77_GLOBALS, callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2d4bea653001, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_2d4bea653001_step), globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_bf20c03f463a, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_9552ca735322, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_b6d4ada8fbbe, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_1c77fda7c66b, step: None, globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_e3fe5725efa3, step: Some(ctb_wasm_sub_85899_84192_1::ChunkFns::f_e3fe5725efa3_step), globals: &[], callees: FN_302_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_dd6cee8d519c, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_dd6cee8d519c_step), globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_064ea8b58b4a, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_064ea8b58b4a_step), globals: &[], callees: FN_279_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_4bde2032203a, step: None, globals: &[], callees: FN_218_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c3475e0185ef, step: None, globals: &[], callees: FN_12_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_354f0c2ef596, step: None, globals: &[], callees: FN_13_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cc1f4320ad2b, step: None, globals: &[], callees: FN_14_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_357e8a367fa4, step: None, globals: &[], callees: FN_15_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b_step), globals: &[], callees: FN_16_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5298e04d048e, step: None, globals: &[], callees: FN_17_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3f3436189a48, step: None, globals: &[], callees: FN_18_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d525914873d9, step: None, globals: &[], callees: FN_19_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_69dfafaa3e98, step: None, globals: &[], callees: FN_21_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cd530265b1d6, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cd530265b1d6_step), globals: &[], callees: FN_22_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7fda3c5d9aa4, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_7fda3c5d9aa4_step), globals: &[], callees: FN_23_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_12e6e450bd4f, step: None, globals: &[], callees: FN_24_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_537c9be479f8, step: None, globals: FN_25_GLOBALS, callees: FN_25_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4e7c496cb694, step: None, globals: FN_26_GLOBALS, callees: FN_26_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_27_GLOBALS, callees: FN_27_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_28_GLOBALS, callees: FN_28_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_29_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_30_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_31_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c51edd93354f, step: None, globals: &[], callees: FN_33_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_9663f9a026bd, step: None, globals: &[], callees: FN_34_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0da42f8f8995, step: None, globals: FN_35_GLOBALS, callees: FN_35_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0da42f8f8995, step: None, globals: FN_36_GLOBALS, callees: FN_36_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_43841176cf48, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_43841176cf48_step), globals: &[], callees: FN_37_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_43841176cf48, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_43841176cf48_step), globals: &[], callees: FN_38_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_9782f055a527, step: None, globals: &[], callees: FN_43_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73941fddd647, step: None, globals: FN_44_GLOBALS, callees: FN_44_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6be2424636c6, step: None, globals: &[], callees: FN_45_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4cc94ea0b07a, step: None, globals: &[], callees: FN_46_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_47_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_48_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_49_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_50_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_51_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_52_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_53_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_54_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_55_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2f89acb9f057, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_2f89acb9f057_step), globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_aed1277777ab, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c3475e0185ef, step: None, globals: &[], callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_354f0c2ef596, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_65771b00fae0, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_357e8a367fa4, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cb63f2722b6b_step), globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5298e04d048e, step: None, globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612_step), globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612_step), globals: &[], callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c250eb859612_step), globals: &[], callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c06aa065d7fb, step: None, globals: &[], callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e20e58a9b56e, step: None, globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_90f1d49bfaff, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_90f1d49bfaff_step), globals: FN_122_GLOBALS, callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_376a2c9a1981, step: None, globals: FN_123_GLOBALS, callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b56b3c67ebf9, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5c247a65eb22, step: None, globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2157b05d0cf5, step: None, globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_a88477485f0e, step: None, globals: &[], callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e1a8ac9575db, step: None, globals: &[], callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d3479f39fe98, step: None, globals: FN_134_GLOBALS, callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_35f6dd36a552, step: None, globals: FN_135_GLOBALS, callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_e633140ffeba, step: None, globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_acba832c74f2, step: None, globals: FN_151_GLOBALS, callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_762236bf623a, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_762236bf623a_step), globals: &[], callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_364b1dbaee10, step: None, globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_544a7d6baff6, step: None, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c3475e0185ef, step: None, globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_354f0c2ef596, step: None, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_431ffa436a16, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_017a9975513b, step: None, globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_38523cae857f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_38523cae857f_step), globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8ecb732b3635, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_8ecb732b3635_step), globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_6e1e5a640697, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_6e1e5a640697_step), globals: FN_182_GLOBALS, callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0565e4414869, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_0565e4414869_step), globals: &[], callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_50506651af81, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_50506651af81_step), globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_8b65e7f8efcf, step: None, globals: &[], callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_05d695297584, step: None, globals: &[], callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e43f43288c7a, step: None, globals: FN_187_GLOBALS, callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0cc895eb398f, step: None, globals: FN_188_GLOBALS, callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_cc9f3ba29873, step: None, globals: &[], callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_00600916f445, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_00600916f445_step), globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_154f40bc80cb, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a3ac25473716, step: None, globals: &[], callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ccb2b153e0b3, step: None, globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_81aaf577d58e, step: None, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_4e9d26accd13, step: None, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_6816ad7743d7, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_110ac9dd893f, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_1f000cdf9108, step: None, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_2::ChunkFns::f_8a167f8d9f8a, step: None, globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2cdce2d07fd3, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ab1422780d4d, step: None, globals: &[], callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa9ae9d855d5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3b12fc430d05, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e14bccc43fda, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2bb9498651a4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0260e27561b7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_50a8aa929a4e, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6b201c7793d9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7c60ad4fd591, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0135d9aa351d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_05275c674cef, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_17e7d6020573, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_415dac53efde, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ea9d9ce995ad, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d173a6c779a9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_21fc3127218b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_364f639db195, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a30181a0bc37, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_09fe1e6a6bcf, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_84f8257a4c66, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa4006f5049a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ab1422780d4d, step: None, globals: &[], callees: FN_389_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a30181a0bc37, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0f1d4d9c6614, step: None, globals: &[], callees: FN_399_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa9ae9d855d5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_01e089db3564, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4ee73c7c3de5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9a0ddc7cfae8, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa9ae9d855d5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cbd30f314254, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_32a0d4d3ef30, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_415_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ab1422780d4d, step: None, globals: &[], callees: FN_417_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2695be77262d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_832b4bcc69ce, step: None, globals: &[], callees: FN_421_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_425_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1d94e8ff43de, step: None, globals: &[], callees: FN_426_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_430_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_875f59036c9b, step: None, globals: &[], callees: FN_42_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_8341680187b1, step: None, globals: &[], callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_8341680187b1, step: None, globals: &[], callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2769c1b37d92, step: None, globals: &[], callees: FN_299_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_84192::ChunkFns::f_d496764a35f5, step: None, globals: &[], callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2e7d1ac59962, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_2e7d1ac59962_step), globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_097fdb4aa362, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_36e828307b80, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_39748ca72535, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_39748ca72535_step), globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0b31828900ec, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_0b31828900ec_step), globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e33a42c42d92, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_4ac91d9c5a03, step: None, globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_28b83e2c20f4, step: None, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_681d7bbd41ab, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_681d7bbd41ab_step), globals: &[], callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_374_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_381_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_424_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e696b6c06c6f, step: None, globals: &[], callees: FN_223_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_14c9154da46c, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_378_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_396_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_433_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_09e9e891e326, step: None, globals: &[], callees: FN_90_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_a78a7a894ab1, step: None, globals: &[], callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b5ca096f3c9a, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_b5ca096f3c9a_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2dfdce0dec87, step: None, globals: &[], callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_08da0b621310, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf44407c8113, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2df7788a6161, step: None, globals: &[], callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_874dd732753d, step: None, globals: &[], callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_538c9d59abd0, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_8a66666b8c44, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_544186fccd95, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_992fae33d9ea, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_483a6e4d9e24, step: None, globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ee7e74da04d2, step: None, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_cf3c25165537, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_83b08e2eee60, step: None, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_e2f4a4ef16a6, step: None, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2f2daf28f1f3, step: None, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_48759f4dffc7, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_7402e46ed610, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_9bf89b6bf414, step: None, globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_3dea3a5e3b79, step: None, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_7b8a4b8d2d83, step: None, globals: &[], callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_405_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_5d068ec32d21, step: None, globals: &[], callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b2cc7dbce0a7, step: None, globals: &[], callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_03890dcff509, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_12a5eba83aff, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_12a5eba83aff_step), globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_3794284d0240, step: None, globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e96ea9dc193f, step: None, globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_420_CALLEES },
];

static BOUND_SIG_P_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_3_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_4_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1683fe470e89, step: None, globals: FN_5_GLOBALS, callees: FN_5_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e9acc1e7e8a8, step: None, globals: FN_6_GLOBALS, callees: FN_6_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b7844aa46a78, step: None, globals: FN_7_GLOBALS, callees: FN_7_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cf7fca72e536, step: None, globals: FN_8_GLOBALS, callees: FN_8_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0de72da6e707, step: None, globals: FN_9_GLOBALS, callees: FN_9_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7d5da43ea591, step: None, globals: FN_11_GLOBALS, callees: FN_11_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_077ec8f1f8cf, step: None, globals: &[], callees: FN_32_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6f42153fd4a7, step: None, globals: &[], callees: FN_39_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_648567787d83, step: None, globals: &[], callees: FN_40_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8342713476ac, step: None, globals: &[], callees: FN_41_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f_step), globals: &[], callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_f3b2432207b6, step: None, globals: &[], callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_628a91205acb, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1549aea9d368, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_1549aea9d368_step), globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_65d9fe9a59f8, step: None, globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6b4a44e24877, step: None, globals: FN_64_GLOBALS, callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_69644f3d49cb, step: None, globals: &[], callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_6ba7aca443fe, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0beae9795c32, step: None, globals: &[], callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_830ab139f5ce, step: None, globals: &[], callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_67bf45b4cf26, step: None, globals: &[], callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_04249f4a045a, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_eebab286deb8, step: None, globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cb00f38725f0, step: None, globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_320175889d27, step: None, globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3a1d7e4c52ec, step: None, globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ad3d5aa464eb, step: None, globals: &[], callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60feafa87b1f_step), globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_dd8cba544858, step: None, globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727_step), globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_d66c7c67cd77, step: None, globals: &[], callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e818defb9d7c, step: None, globals: FN_101_GLOBALS, callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_99ed01acf87b, step: None, globals: FN_102_GLOBALS, callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b00d8845b39a, step: None, globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_43be9eb84c8c, step: None, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1683fe470e89, step: None, globals: FN_105_GLOBALS, callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e9acc1e7e8a8, step: None, globals: FN_106_GLOBALS, callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_b7844aa46a78, step: None, globals: FN_107_GLOBALS, callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_02a16ba77a23, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_02a16ba77a23_step), globals: FN_117_GLOBALS, callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_9ac1833b3c8b, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_9ac1833b3c8b_step), globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_670a7cc0317f, step: None, globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_077ec8f1f8cf, step: None, globals: &[], callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363_step), globals: &[], callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363_step), globals: &[], callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_57a7b2fb4363_step), globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_f7ade99a13ff, step: None, globals: FN_139_GLOBALS, callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_1aa85230c927, step: None, globals: &[], callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3ac861ef9474, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cf84e007e359, step: None, globals: &[], callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_de6a2528be13, step: None, globals: FN_154_GLOBALS, callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_c9a571edbe1f, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_c9a571edbe1f_step), globals: &[], callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7c588c8f2699, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_7c588c8f2699_step), globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_a0c4d6e38317, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_a0c4d6e38317_step), globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_2762e8206727_step), globals: &[], callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3f0c4f145627, step: None, globals: FN_160_GLOBALS, callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_1fa6376f396a, step: None, globals: FN_161_GLOBALS, callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_de6708905a1c, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_de6708905a1c_step), globals: FN_162_GLOBALS, callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1_step), globals: FN_163_GLOBALS, callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be_step), globals: FN_164_GLOBALS, callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_639e4714cd6e, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_639e4714cd6e_step), globals: FN_165_GLOBALS, callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_8fdeea236ef1_step), globals: FN_166_GLOBALS, callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_60dda59cb5be_step), globals: FN_167_GLOBALS, callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cbcfba845ae5, step: None, globals: FN_177_GLOBALS, callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_30cc389c0f84, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_30cc389c0f84_step), globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a82d411b4c2d, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_76503d988970, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_137a76fa0ea3, step: None, globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_935263223d9f, step: None, globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_7009760eafe7, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_62d1a1f21a40, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_384c1748e79f, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_90e10156fd55, step: None, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_341437f1b216, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_05a03e4d82db, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_55c2957ccbd2, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_b4c073ba0967, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_b4b6571f4e27, step: Some(ctb_wasm_sub_85899_83092_2::ChunkFns::f_b4b6571f4e27_step), globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_35556499b013, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_d6afb4ea3629, step: None, globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_c2585e44e9b1, step: None, globals: &[], callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_8b0f21141b6f, step: None, globals: &[], callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_176f5cca0f71, step: None, globals: &[], callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d31648c695b2, step: None, globals: &[], callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0209bf5e4566, step: Some(ctb_wasm_sub_85899_83092_3::ChunkFns::f_0209bf5e4566_step), globals: &[], callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4b0d149022f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1bd693fbca57, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2e094e29f669, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_f89cc13f486e, step: None, globals: &[], callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4b5f67b4d34f, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_650d2dcfa171, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c88f7aec9f41, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c88f7aec9f41, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0109d1e70e2e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_0f5ba994fe97, step: None, globals: &[], callees: FN_261_CALLEES },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b61d7618895a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b2486a3e1acb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d5f23a9f3513, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_1_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_ea0e2f37f9be, step: None, globals: &[], callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_db654497aa66, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3273f57b5dbb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_39d533c81bb8, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4fb0cbf8bc7d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_30250a46708a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_16cfe89e68ec, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_88306156d19e, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_911072cb2118, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_73858123711b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_4fb0cbf8bc7d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_432_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_82d4622b7870, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fef8878682fd, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_72aca109d1c6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_409dbcdd7d21, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f94216847da2, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a350a5ff52da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f704b5f5a7d7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ae6554e80190, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_a350a5ff52da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_72aca109d1c6, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7f921a2e0bae, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_cf5d3201a471, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_cf5d3201a471_step), globals: &[], callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7c7facfd4f1b, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_f79c1b16319d, step: None, globals: FN_153_GLOBALS, callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_4cd0b81bb519, step: Some(ctb_wasm_sub_85899_83092::ChunkFns::f_4cd0b81bb519_step), globals: &[], callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2a0326e0e53a, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_2a0326e0e53a_step), globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_f8ad94c0c56e, step: None, globals: &[], callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a2cbc6a6adf, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7b290094a1d0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9a63145a4e81, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_422_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_423_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6ded545170db, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0683dc88b8af, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0683dc88b8af, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_1021edbb353f, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_1021edbb353f_step), globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a2b8a12efcb9, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_1872fa47db22, step: Some(ctb_wasm_sub_85899_83092_1::ChunkFns::f_1872fa47db22_step), globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_434_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_031f3de91df6, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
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
    sig_p_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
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
    (2229905u128, [0xb4, 0x1e, 0x1b, 0xa3, 0x84, 0xed, 0x04, 0x3e, 0x47, 0xd6, 0xcc, 0xe6, 0xed, 0x14, 0xe7, 0x68, 0x08, 0x7c, 0xa6, 0xf3, 0x96, 0xeb, 0x92, 0xa9, 0xf5, 0xfd, 0xc4, 0xb8, 0x21, 0xff, 0x14, 0x17]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_88792/f1681@l8589993914",
    accounting_version: 2u32,
    wasm_sha256: [0xf6, 0xdb, 0x6c, 0xd1, 0x0d, 0xbf, 0x6c, 0x84, 0x8a, 0x8a, 0x32, 0x8f, 0x5b, 0x24, 0xce, 0x32, 0xb8, 0x25, 0xff, 0x8c, 0xd8, 0x64, 0xba, 0x11, 0x64, 0x0f, 0xc1, 0xda, 0x0e, 0x21, 0x60, 0x41],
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
const FN_0_CALLEES: &[usize] = &[92usize];
const FN_1_CALLEES: &[usize] = &[0usize, 92usize];
const FN_2_CALLEES: &[usize] = &[0usize, 92usize];
const FN_3_CALLEES: &[usize] = &[0usize, 92usize];
const FN_4_CALLEES: &[usize] = &[0usize, 92usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 92usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 10usize, 92usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 11usize, 92usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 92usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 12usize, 92usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_12_CALLEES: &[usize] = &[0usize, 110usize];
const FN_13_CALLEES: &[usize] = &[0usize, 110usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 92usize];
const FN_19_CALLEES: &[usize] = &[0usize, 92usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 92usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 110usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 92usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 92usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 92usize];
const FN_29_CALLEES: &[usize] = &[0usize, 92usize];
const FN_30_CALLEES: &[usize] = &[0usize, 92usize];
const FN_31_CALLEES: &[usize] = &[0usize, 92usize];
const FN_32_CALLEES: &[usize] = &[0usize, 92usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 111usize, 0usize, 92usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 111usize, 1usize, 92usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 92usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 92usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 111usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 111usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 112usize];
const FN_40_CALLEES: &[usize] = &[0usize, 112usize];
const FN_41_CALLEES: &[usize] = &[0usize, 112usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 111usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 111usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 110usize, 92usize, 2usize, 93usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 113usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 92usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 92usize];
const FN_47_CALLEES: &[usize] = &[0usize, 13usize];
const FN_48_CALLEES: &[usize] = &[0usize, 14usize];
const FN_49_CALLEES: &[usize] = &[0usize, 15usize];
const FN_50_CALLEES: &[usize] = &[0usize, 27usize];
const FN_51_CALLEES: &[usize] = &[0usize, 28usize];
const FN_52_CALLEES: &[usize] = &[0usize, 28usize];
const FN_53_CALLEES: &[usize] = &[0usize, 28usize];
const FN_54_CALLEES: &[usize] = &[0usize, 21usize];
const FN_55_CALLEES: &[usize] = &[0usize, 22usize];
const FN_56_CALLEES: &[usize] = &[0usize, 92usize];
const FN_57_CALLEES: &[usize] = &[0usize, 92usize];
const FN_58_CALLEES: &[usize] = &[0usize, 0usize];
const FN_59_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_60_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_61_CALLEES: &[usize] = &[0usize, 92usize];
const FN_62_CALLEES: &[usize] = &[0usize, 14usize];
const FN_63_CALLEES: &[usize] = &[0usize];
const FN_64_GLOBALS: &[usize] = &[15usize];
const FN_64_CALLEES: &[usize] = &[0usize, 18usize, 2usize, 10usize];
const FN_65_CALLEES: &[usize] = &[0usize];
const FN_66_GLOBALS: &[usize] = &[15usize];
const FN_66_CALLEES: &[usize] = &[0usize, 20usize, 2usize, 10usize];
const FN_67_CALLEES: &[usize] = &[0usize, 13usize, 9usize, 111usize, 112usize, 1usize];
const FN_68_CALLEES: &[usize] = &[0usize, 11usize, 13usize, 114usize, 0usize, 111usize, 112usize, 13usize, 9usize, 20usize, 94usize, 115usize];
const FN_69_CALLEES: &[usize] = &[0usize, 0usize, 9usize, 0usize, 95usize];
const FN_70_CALLEES: &[usize] = &[0usize, 9usize, 11usize, 13usize, 0usize, 0usize, 95usize];
const FN_71_CALLEES: &[usize] = &[0usize, 2usize, 92usize, 22usize, 116usize, 1usize, 117usize, 118usize, 119usize, 0usize, 19usize, 17usize, 114usize, 112usize, 2usize, 12usize, 1usize];
const FN_72_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 22usize, 116usize, 92usize, 14usize, 120usize, 121usize, 118usize, 1usize, 0usize, 95usize];
const FN_73_CALLEES: &[usize] = &[0usize, 19usize, 14usize, 92usize];
const FN_74_CALLEES: &[usize] = &[0usize, 25usize, 14usize, 92usize];
const FN_75_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 14usize, 14usize, 22usize, 16usize, 19usize, 20usize, 95usize];
const FN_76_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 14usize, 14usize, 19usize, 95usize];
const FN_77_GLOBALS: &[usize] = &[8usize];
const FN_77_CALLEES: &[usize] = &[0usize, 110usize, 14usize, 15usize, 92usize, 13usize, 14usize, 14usize, 10usize, 112usize, 15usize, 20usize, 2usize, 23usize, 95usize];
const FN_78_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_79_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_80_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 14usize, 14usize, 2usize, 16usize, 22usize, 119usize, 112usize, 115usize, 2usize, 95usize];
const FN_81_CALLEES: &[usize] = &[0usize, 19usize];
const FN_82_CALLEES: &[usize] = &[0usize, 24usize, 19usize, 1usize];
const FN_83_CALLEES: &[usize] = &[0usize, 24usize, 28usize, 0usize];
const FN_84_CALLEES: &[usize] = &[0usize, 2usize, 92usize, 24usize, 19usize, 1usize];
const FN_85_CALLEES: &[usize] = &[0usize, 24usize, 19usize, 92usize, 9usize, 1usize, 95usize, 11usize, 13usize];
const FN_86_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 92usize, 24usize, 19usize, 13usize, 95usize, 14usize];
const FN_87_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 24usize, 19usize, 20usize, 21usize, 9usize, 95usize, 111usize, 94usize, 13usize];
const FN_88_GLOBALS: &[usize] = &[8usize];
const FN_88_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 92usize, 19usize, 0usize, 17usize];
const FN_89_CALLEES: &[usize] = &[0usize, 24usize, 19usize, 92usize, 1usize, 5usize, 29usize, 9usize, 95usize, 111usize, 94usize, 115usize, 119usize, 13usize];
const FN_90_CALLEES: &[usize] = &[0usize, 22usize, 116usize, 117usize, 118usize, 119usize];
const FN_91_CALLEES: &[usize] = &[0usize, 92usize, 0usize, 122usize, 9usize, 22usize, 17usize, 0usize, 95usize];
const FN_92_CALLEES: &[usize] = &[0usize, 92usize];
const FN_93_CALLEES: &[usize] = &[0usize, 92usize];
const FN_94_CALLEES: &[usize] = &[0usize, 0usize];
const FN_95_CALLEES: &[usize] = &[0usize];
const FN_96_CALLEES: &[usize] = &[0usize, 92usize];
const FN_97_CALLEES: &[usize] = &[0usize, 3usize];
const FN_98_CALLEES: &[usize] = &[0usize, 92usize];
const FN_99_CALLEES: &[usize] = &[0usize, 92usize];
const FN_100_CALLEES: &[usize] = &[0usize, 92usize];
const FN_101_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_101_CALLEES: &[usize] = &[0usize, 31usize, 92usize];
const FN_102_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_102_CALLEES: &[usize] = &[0usize, 33usize, 92usize, 32usize];
const FN_103_GLOBALS: &[usize] = &[1usize];
const FN_103_CALLEES: &[usize] = &[0usize, 92usize];
const FN_104_GLOBALS: &[usize] = &[1usize];
const FN_104_CALLEES: &[usize] = &[0usize, 39usize, 92usize, 15usize];
const FN_105_GLOBALS: &[usize] = &[1usize];
const FN_105_CALLEES: &[usize] = &[0usize, 92usize];
const FN_106_GLOBALS: &[usize] = &[1usize];
const FN_106_CALLEES: &[usize] = &[0usize, 10usize, 92usize];
const FN_107_GLOBALS: &[usize] = &[1usize];
const FN_107_CALLEES: &[usize] = &[0usize, 11usize, 92usize];
const FN_108_CALLEES: &[usize] = &[0usize, 123usize];
const FN_109_CALLEES: &[usize] = &[0usize, 123usize];
const FN_110_CALLEES: &[usize] = &[0usize];
const FN_111_CALLEES: &[usize] = &[0usize, 42usize];
const FN_112_CALLEES: &[usize] = &[0usize, 42usize];
const FN_113_CALLEES: &[usize] = &[0usize, 42usize];
const FN_114_CALLEES: &[usize] = &[0usize, 32usize, 6usize, 31usize];
const FN_115_CALLEES: &[usize] = &[0usize, 32usize, 7usize, 31usize];
const FN_116_CALLEES: &[usize] = &[0usize, 32usize, 8usize, 31usize];
const FN_117_GLOBALS: &[usize] = &[16usize];
const FN_117_CALLEES: &[usize] = &[0usize, 47usize];
const FN_118_GLOBALS: &[usize] = &[8usize];
const FN_118_CALLEES: &[usize] = &[0usize, 33usize, 32usize, 7usize];
const FN_119_GLOBALS: &[usize] = &[19usize, 16usize, 1usize];
const FN_119_CALLEES: &[usize] = &[0usize, 123usize, 92usize, 44usize];
const FN_120_CALLEES: &[usize] = &[0usize, 46usize];
const FN_121_CALLEES: &[usize] = &[0usize, 47usize];
const FN_122_GLOBALS: &[usize] = &[16usize];
const FN_122_CALLEES: &[usize] = &[0usize, 123usize, 45usize, 11usize, 8usize, 33usize, 0usize, 3usize];
const FN_123_GLOBALS: &[usize] = &[16usize, 19usize, 18usize];
const FN_123_CALLEES: &[usize] = &[0usize, 123usize];
const FN_124_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_124_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 92usize];
const FN_125_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_125_CALLEES: &[usize] = &[0usize, 50usize, 47usize, 92usize];
const FN_126_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 51usize, 48usize, 92usize];
const FN_127_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize, 1usize];
const FN_127_CALLEES: &[usize] = &[0usize, 123usize, 92usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_128_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize];
const FN_128_CALLEES: &[usize] = &[0usize, 123usize, 92usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_129_CALLEES: &[usize] = &[0usize, 57usize, 33usize, 92usize, 46usize, 47usize];
const FN_130_CALLEES: &[usize] = &[0usize, 92usize];
const FN_131_CALLEES: &[usize] = &[0usize, 92usize];
const FN_132_CALLEES: &[usize] = &[0usize, 92usize];
const FN_133_CALLEES: &[usize] = &[0usize, 92usize];
const FN_134_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_134_CALLEES: &[usize] = &[0usize, 92usize, 32usize, 19usize, 31usize];
const FN_135_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_135_CALLEES: &[usize] = &[0usize, 92usize, 0usize, 111usize, 1usize, 2usize];
const FN_136_CALLEES: &[usize] = &[0usize, 32usize, 9usize];
const FN_137_CALLEES: &[usize] = &[0usize, 32usize, 10usize];
const FN_138_CALLEES: &[usize] = &[0usize, 32usize, 11usize];
const FN_139_GLOBALS: &[usize] = &[19usize];
const FN_139_CALLEES: &[usize] = &[0usize, 123usize];
const FN_140_CALLEES: &[usize] = &[0usize, 46usize];
const FN_141_CALLEES: &[usize] = &[0usize, 53usize];
const FN_142_CALLEES: &[usize] = &[0usize, 54usize];
const FN_143_CALLEES: &[usize] = &[0usize, 55usize];
const FN_144_CALLEES: &[usize] = &[0usize, 56usize];
const FN_145_CALLEES: &[usize] = &[0usize, 52usize, 57usize];
const FN_146_CALLEES: &[usize] = &[0usize, 57usize];
const FN_147_CALLEES: &[usize] = &[0usize, 58usize];
const FN_148_CALLEES: &[usize] = &[0usize, 62usize];
const FN_149_CALLEES: &[usize] = &[0usize, 63usize];
const FN_150_CALLEES: &[usize] = &[0usize, 2usize, 25usize, 1usize];
const FN_151_GLOBALS: &[usize] = &[21usize];
const FN_151_CALLEES: &[usize] = &[0usize, 53usize, 92usize];
const FN_152_CALLEES: &[usize] = &[0usize];
const FN_153_GLOBALS: &[usize] = &[21usize];
const FN_153_CALLEES: &[usize] = &[0usize, 10usize, 0usize, 92usize];
const FN_154_GLOBALS: &[usize] = &[21usize];
const FN_154_CALLEES: &[usize] = &[0usize, 92usize];
const FN_155_CALLEES: &[usize] = &[0usize, 55usize];
const FN_156_CALLEES: &[usize] = &[0usize, 10usize, 0usize, 92usize, 73usize];
const FN_157_CALLEES: &[usize] = &[0usize, 45usize, 57usize, 33usize, 73usize];
const FN_158_CALLEES: &[usize] = &[0usize, 5usize, 73usize, 1usize];
const FN_159_CALLEES: &[usize] = &[0usize, 6usize];
const FN_160_GLOBALS: &[usize] = &[8usize];
const FN_160_CALLEES: &[usize] = &[0usize, 92usize, 25usize, 1usize, 0usize];
const FN_161_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_161_CALLEES: &[usize] = &[0usize, 92usize, 60usize];
const FN_162_GLOBALS: &[usize] = &[16usize, 1usize, 19usize];
const FN_162_CALLEES: &[usize] = &[0usize, 60usize, 92usize, 0usize, 110usize, 37usize, 46usize];
const FN_163_GLOBALS: &[usize] = &[1usize];
const FN_163_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 2usize];
const FN_164_GLOBALS: &[usize] = &[1usize];
const FN_164_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 3usize];
const FN_165_GLOBALS: &[usize] = &[1usize];
const FN_165_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 4usize];
const FN_166_GLOBALS: &[usize] = &[1usize];
const FN_166_CALLEES: &[usize] = &[0usize, 62usize, 92usize, 39usize];
const FN_167_GLOBALS: &[usize] = &[1usize];
const FN_167_CALLEES: &[usize] = &[0usize, 62usize, 92usize, 40usize];
const FN_168_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 23usize, 1usize, 10usize, 1usize, 0usize, 15usize, 95usize, 73usize];
const FN_169_CALLEES: &[usize] = &[0usize, 2usize, 25usize];
const FN_170_CALLEES: &[usize] = &[0usize, 75usize, 96usize];
const FN_171_CALLEES: &[usize] = &[0usize, 124usize];
const FN_172_CALLEES: &[usize] = &[0usize, 124usize];
const FN_173_CALLEES: &[usize] = &[0usize, 76usize];
const FN_174_CALLEES: &[usize] = &[0usize, 76usize];
const FN_175_CALLEES: &[usize] = &[0usize, 76usize];
const FN_176_CALLEES: &[usize] = &[0usize, 76usize];
const FN_177_GLOBALS: &[usize] = &[21usize];
const FN_177_CALLEES: &[usize] = &[0usize, 54usize, 92usize];
const FN_178_CALLEES: &[usize] = &[0usize, 92usize];
const FN_179_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 25usize, 10usize, 15usize, 0usize, 95usize];
const FN_180_CALLEES: &[usize] = &[0usize, 14usize, 25usize, 1usize, 2usize, 10usize, 15usize, 95usize, 53usize];
const FN_181_CALLEES: &[usize] = &[0usize, 92usize, 1usize, 26usize, 25usize, 23usize, 0usize, 10usize, 1usize, 0usize, 95usize, 53usize];
const FN_182_GLOBALS: &[usize] = &[21usize];
const FN_182_CALLEES: &[usize] = &[0usize, 83usize, 73usize, 75usize, 84usize];
const FN_183_CALLEES: &[usize] = &[0usize, 68usize, 86usize];
const FN_184_CALLEES: &[usize] = &[0usize, 85usize, 73usize];
const FN_185_CALLEES: &[usize] = &[0usize, 23usize, 2usize, 25usize];
const FN_186_CALLEES: &[usize] = &[0usize, 75usize, 92usize, 25usize, 26usize, 2usize, 1usize, 10usize, 1usize, 95usize, 53usize, 1usize, 111usize, 0usize, 0usize, 126usize, 23usize, 127usize, 89usize];
const FN_187_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_187_CALLEES: &[usize] = &[0usize, 54usize, 92usize, 90usize, 73usize];
const FN_188_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_188_CALLEES: &[usize] = &[0usize, 54usize, 92usize, 90usize, 73usize];
const FN_189_CALLEES: &[usize] = &[0usize, 92usize, 69usize, 86usize, 92usize];
const FN_190_CALLEES: &[usize] = &[0usize, 90usize, 73usize];
const FN_191_CALLEES: &[usize] = &[0usize];
const FN_192_CALLEES: &[usize] = &[0usize];
const FN_193_CALLEES: &[usize] = &[0usize];
const FN_194_CALLEES: &[usize] = &[0usize];
const FN_195_CALLEES: &[usize] = &[0usize, 54usize];
const FN_196_CALLEES: &[usize] = &[0usize, 91usize];
const FN_197_CALLEES: &[usize] = &[0usize, 92usize];
const FN_198_CALLEES: &[usize] = &[0usize, 92usize];
const FN_199_CALLEES: &[usize] = &[0usize, 93usize];
const FN_200_CALLEES: &[usize] = &[0usize, 24usize, 89usize, 23usize];
const FN_201_CALLEES: &[usize] = &[0usize, 2usize];
const FN_202_CALLEES: &[usize] = &[0usize, 2usize];
const FN_203_CALLEES: &[usize] = &[0usize, 0usize, 92usize];
const FN_204_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_205_CALLEES: &[usize] = &[0usize, 92usize];
const FN_206_CALLEES: &[usize] = &[0usize, 92usize];
const FN_207_CALLEES: &[usize] = &[0usize, 92usize];
const FN_208_CALLEES: &[usize] = &[0usize, 0usize, 92usize, 1usize, 0usize];
const FN_209_CALLEES: &[usize] = &[0usize, 92usize, 1usize];
const FN_210_CALLEES: &[usize] = &[0usize, 14usize, 14usize];
const FN_211_CALLEES: &[usize] = &[0usize, 15usize, 14usize];
const FN_212_CALLEES: &[usize] = &[0usize, 1usize];
const FN_213_CALLEES: &[usize] = &[0usize, 25usize, 16usize];
const FN_214_CALLEES: &[usize] = &[0usize, 38usize, 16usize];
const FN_215_CALLEES: &[usize] = &[0usize, 26usize, 16usize];
const FN_216_CALLEES: &[usize] = &[0usize, 4usize, 6usize];
const FN_217_CALLEES: &[usize] = &[0usize, 2usize, 16usize];
const FN_218_CALLEES: &[usize] = &[0usize, 1usize, 16usize];
const FN_219_CALLEES: &[usize] = &[0usize, 92usize, 9usize, 11usize, 128usize, 13usize, 2usize, 27usize, 95usize];
const FN_220_CALLEES: &[usize] = &[0usize, 5usize, 1usize, 0usize, 92usize, 8usize, 129usize];
const FN_221_CALLEES: &[usize] = &[0usize, 9usize, 13usize, 24usize, 11usize, 0usize, 1usize, 95usize];
const FN_222_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 14usize, 24usize, 39usize, 16usize, 1usize];
const FN_223_CALLEES: &[usize] = &[0usize, 1usize, 24usize, 19usize, 1usize];
const FN_224_CALLEES: &[usize] = &[0usize, 1usize, 24usize, 19usize, 1usize, 92usize];
const FN_225_CALLEES: &[usize] = &[0usize, 1usize, 24usize, 19usize, 0usize, 92usize, 1usize, 2usize];
const FN_226_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 92usize];
const FN_227_CALLEES: &[usize] = &[0usize, 1usize, 24usize, 19usize, 9usize, 0usize, 92usize, 2usize];
const FN_228_CALLEES: &[usize] = &[0usize, 1usize, 5usize, 29usize, 92usize];
const FN_229_CALLEES: &[usize] = &[0usize, 0usize, 24usize, 21usize, 1usize, 1usize, 19usize, 13usize, 4usize, 14usize, 95usize, 92usize];
const FN_230_CALLEES: &[usize] = &[0usize, 1usize, 24usize, 20usize, 19usize];
const FN_231_CALLEES: &[usize] = &[0usize, 1usize, 24usize, 19usize, 1usize, 2usize, 14usize];
const FN_232_CALLEES: &[usize] = &[0usize, 1usize, 24usize, 1usize, 20usize, 21usize, 72usize, 92usize, 19usize, 0usize, 1usize, 11usize, 2usize, 13usize, 14usize, 95usize, 10usize];
const FN_233_CALLEES: &[usize] = &[0usize, 92usize, 130usize];
const FN_234_CALLEES: &[usize] = &[0usize];
const FN_235_CALLEES: &[usize] = &[0usize];
const FN_236_CALLEES: &[usize] = &[0usize];
const FN_237_CALLEES: &[usize] = &[0usize, 1usize, 24usize, 19usize, 1usize, 92usize, 1usize, 5usize, 0usize, 1usize, 0usize, 6usize, 4usize, 9usize, 76usize, 14usize, 13usize, 14usize, 95usize, 11usize, 13usize, 2usize, 0usize, 10usize, 10usize, 8usize, 16usize, 2usize, 77usize, 78usize, 79usize, 72usize];
const FN_238_CALLEES: &[usize] = &[0usize, 0usize, 7usize, 8usize, 14usize, 9usize, 13usize, 1usize, 24usize, 19usize, 1usize, 92usize, 14usize, 15usize, 95usize, 2usize];
const FN_239_CALLEES: &[usize] = &[0usize, 1usize, 24usize, 19usize, 1usize, 5usize, 6usize, 14usize, 11usize, 13usize, 2usize, 0usize, 10usize, 9usize, 8usize, 4usize];
const FN_240_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 24usize, 19usize, 1usize, 2usize];
const FN_241_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 24usize, 19usize, 1usize, 12usize, 75usize, 0usize, 13usize, 10usize, 9usize, 14usize, 95usize];
const FN_242_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 13usize, 1usize, 24usize, 19usize, 1usize, 7usize, 8usize, 9usize, 14usize, 92usize, 14usize, 95usize, 3usize, 2usize, 21usize];
const FN_243_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 13usize, 1usize, 24usize, 19usize, 1usize, 7usize, 8usize, 14usize, 9usize, 92usize, 14usize, 95usize, 72usize, 15usize, 16usize];
const FN_244_CALLEES: &[usize] = &[0usize, 131usize];
const FN_245_CALLEES: &[usize] = &[0usize, 104usize, 28usize, 131usize, 1usize, 92usize, 14usize];
const FN_246_CALLEES: &[usize] = &[0usize, 7usize, 0usize, 4usize];
const FN_247_CALLEES: &[usize] = &[0usize, 104usize, 28usize, 131usize, 1usize, 92usize, 14usize];
const FN_248_CALLEES: &[usize] = &[0usize, 28usize, 117usize, 1usize, 92usize, 8usize, 129usize, 14usize];
const FN_249_CALLEES: &[usize] = &[0usize, 117usize, 92usize];
const FN_250_CALLEES: &[usize] = &[0usize, 117usize, 24usize, 92usize];
const FN_251_CALLEES: &[usize] = &[0usize, 3usize, 6usize, 24usize, 0usize, 4usize, 2usize, 0usize];
const FN_252_CALLEES: &[usize] = &[0usize, 117usize, 2usize, 1usize, 0usize, 24usize, 1usize, 118usize, 120usize, 121usize, 132usize, 0usize];
const FN_253_CALLEES: &[usize] = &[0usize, 117usize, 3usize, 0usize, 1usize, 0usize, 2usize, 24usize, 0usize, 0usize, 1usize, 0usize];
const FN_254_CALLEES: &[usize] = &[0usize, 24usize, 131usize, 10usize, 92usize, 1usize, 130usize, 121usize, 133usize, 128usize];
const FN_255_CALLEES: &[usize] = &[0usize, 121usize, 73usize, 120usize, 13usize, 117usize, 14usize, 95usize, 92usize, 0usize];
const FN_256_CALLEES: &[usize] = &[0usize, 117usize, 73usize, 24usize, 118usize, 1usize];
const FN_257_CALLEES: &[usize] = &[0usize, 24usize, 4usize, 1usize];
const FN_258_CALLEES: &[usize] = &[0usize, 117usize, 120usize, 121usize, 132usize, 1usize, 1usize];
const FN_259_CALLEES: &[usize] = &[0usize];
const FN_260_CALLEES: &[usize] = &[0usize, 20usize, 92usize, 134usize, 0usize, 11usize, 16usize, 117usize, 24usize, 9usize, 95usize];
const FN_261_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 0usize, 1usize];
const FN_262_CALLEES: &[usize] = &[0usize, 17usize, 13usize, 24usize, 10usize, 130usize, 1usize, 18usize, 14usize, 92usize, 73usize, 95usize, 131usize, 1usize, 117usize, 0usize, 28usize, 6usize, 135usize, 5usize, 8usize, 129usize, 90usize, 29usize, 30usize, 2usize, 16usize];
const FN_263_CALLEES: &[usize] = &[0usize, 120usize, 121usize];
const FN_264_CALLEES: &[usize] = &[0usize, 120usize, 121usize];
const FN_265_CALLEES: &[usize] = &[0usize, 117usize];
const FN_266_CALLEES: &[usize] = &[0usize, 136usize, 117usize, 24usize, 82usize, 120usize, 121usize];
const FN_267_CALLEES: &[usize] = &[0usize, 117usize, 136usize];
const FN_268_CALLEES: &[usize] = &[0usize, 117usize, 136usize];
const FN_269_CALLEES: &[usize] = &[0usize, 131usize, 2usize, 24usize, 130usize, 117usize];
const FN_270_CALLEES: &[usize] = &[0usize, 24usize, 106usize, 1usize];
const FN_271_CALLEES: &[usize] = &[0usize, 24usize, 131usize, 108usize, 10usize, 92usize, 1usize, 2usize, 130usize, 73usize, 112usize, 117usize];
const FN_272_CALLEES: &[usize] = &[0usize, 73usize];
const FN_273_CALLEES: &[usize] = &[0usize, 117usize, 73usize, 84usize, 103usize, 24usize, 1usize, 13usize, 14usize, 95usize, 92usize, 2usize, 120usize, 121usize, 1usize, 137usize, 107usize, 83usize, 81usize, 105usize, 0usize, 118usize, 130usize];
const FN_274_CALLEES: &[usize] = &[0usize, 117usize];
const FN_275_CALLEES: &[usize] = &[0usize, 117usize];
const FN_276_CALLEES: &[usize] = &[0usize, 117usize, 0usize, 0usize, 16usize];
const FN_277_CALLEES: &[usize] = &[0usize, 85usize, 0usize, 0usize, 16usize];
const FN_278_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 6usize, 0usize];
const FN_279_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 85usize, 0usize];
const FN_280_CALLEES: &[usize] = &[0usize, 1usize, 6usize];
const FN_281_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_282_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_283_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_284_CALLEES: &[usize] = &[0usize, 121usize, 117usize, 120usize];
const FN_285_CALLEES: &[usize] = &[0usize, 74usize, 1usize, 0usize, 3usize, 2usize, 0usize, 29usize, 0usize, 3usize, 0usize, 16usize];
const FN_286_CALLEES: &[usize] = &[0usize, 3usize, 117usize, 105usize, 0usize, 121usize, 1usize, 85usize, 2usize, 0usize, 74usize, 6usize, 83usize, 12usize, 0usize, 0usize, 0usize, 16usize, 0usize, 3usize, 1usize];
const FN_287_CALLEES: &[usize] = &[0usize, 3usize, 117usize, 0usize, 1usize, 121usize, 0usize, 74usize, 85usize, 2usize, 6usize, 12usize, 10usize, 1usize, 0usize, 3usize, 0usize];
const FN_288_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 117usize, 74usize, 0usize, 6usize, 121usize, 0usize, 111usize, 1usize, 0usize, 0usize, 0usize, 85usize, 2usize, 83usize, 12usize, 0usize, 1usize, 0usize, 0usize, 0usize, 16usize, 3usize, 10usize, 11usize, 86usize, 24usize, 1usize];
const FN_289_CALLEES: &[usize] = &[0usize, 3usize, 117usize, 0usize, 74usize, 1usize, 0usize, 6usize, 0usize, 2usize, 12usize, 0usize, 3usize, 1usize, 24usize, 0usize];
const FN_290_CALLEES: &[usize] = &[0usize, 24usize, 130usize, 1usize];
const FN_291_CALLEES: &[usize] = &[0usize, 24usize, 130usize, 1usize];
const FN_292_CALLEES: &[usize] = &[0usize, 1usize, 136usize, 1usize, 1usize, 0usize, 6usize, 12usize, 0usize, 92usize, 137usize, 0usize];
const FN_293_CALLEES: &[usize] = &[0usize, 117usize, 3usize, 0usize, 27usize, 16usize, 1usize, 0usize, 0usize, 24usize, 1usize, 0usize, 0usize, 1usize, 7usize, 6usize, 92usize, 5usize, 2usize, 13usize, 3usize, 14usize, 95usize, 1usize, 0usize, 4usize, 130usize, 0usize, 137usize, 1usize, 0usize, 0usize, 0usize, 0usize, 118usize, 16usize, 1usize, 87usize, 0usize, 6usize, 1usize, 74usize, 12usize, 2usize, 106usize, 10usize, 1usize, 109usize, 3usize, 5usize, 0usize, 1usize, 2usize];
const FN_294_CALLEES: &[usize] = &[0usize, 1usize, 117usize, 1usize, 3usize, 5usize, 0usize, 6usize, 13usize, 92usize, 14usize, 73usize, 0usize, 95usize];
const FN_295_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 1usize, 3usize, 5usize, 6usize, 0usize, 2usize, 73usize, 92usize, 1usize, 0usize, 14usize, 95usize, 24usize, 2usize, 1usize, 8usize, 130usize, 7usize, 16usize];
const FN_296_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 24usize, 19usize, 18usize, 14usize, 19usize, 95usize];
const FN_297_CALLEES: &[usize] = &[0usize, 88usize, 80usize, 13usize, 24usize, 1usize, 2usize, 16usize, 1usize, 95usize];
const FN_298_CALLEES: &[usize] = &[0usize, 117usize, 24usize, 92usize, 73usize];
const FN_299_CALLEES: &[usize] = &[0usize, 24usize, 130usize, 1usize];
const FN_300_CALLEES: &[usize] = &[0usize, 117usize, 1usize, 12usize, 0usize, 0usize];
const FN_301_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 24usize, 19usize, 1usize, 9usize, 4usize, 6usize, 5usize, 2usize, 10usize, 0usize, 92usize, 0usize, 14usize, 1usize, 95usize];
const FN_302_CALLEES: &[usize] = &[0usize, 117usize, 24usize, 92usize, 130usize, 73usize, 13usize, 14usize, 95usize];
const FN_303_CALLEES: &[usize] = &[0usize, 92usize, 2usize, 1usize, 22usize, 120usize, 121usize, 128usize, 118usize];
const FN_304_CALLEES: &[usize] = &[0usize, 71usize];
const FN_305_CALLEES: &[usize] = &[92usize];
const FN_323_CALLEES: &[usize] = &[92usize];
const FN_333_CALLEES: &[usize] = &[92usize];
const FN_334_CALLEES: &[usize] = &[92usize];
const FN_337_CALLEES: &[usize] = &[92usize];
const FN_338_CALLEES: &[usize] = &[92usize];
const FN_340_CALLEES: &[usize] = &[92usize];
const FN_342_CALLEES: &[usize] = &[92usize];
const FN_344_CALLEES: &[usize] = &[92usize];
const FN_349_CALLEES: &[usize] = &[92usize];
const FN_352_CALLEES: &[usize] = &[125usize];
const FN_354_CALLEES: &[usize] = &[92usize];
const FN_361_CALLEES: &[usize] = &[92usize];
const FN_367_CALLEES: &[usize] = &[92usize];
const FN_368_CALLEES: &[usize] = &[92usize];
const FN_369_CALLEES: &[usize] = &[92usize];
const FN_370_CALLEES: &[usize] = &[92usize];
const FN_371_CALLEES: &[usize] = &[92usize];
const FN_372_CALLEES: &[usize] = &[136usize];
const FN_373_CALLEES: &[usize] = &[117usize, 135usize];
const FN_377_CALLEES: &[usize] = &[92usize];
const FN_379_CALLEES: &[usize] = &[92usize];
const FN_380_CALLEES: &[usize] = &[92usize];
const FN_381_CALLEES: &[usize] = &[0usize, 92usize, 91usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_96cdc31491a4, step: None, globals: &[], callees: FN_289_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0360b08fd203, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4_step), globals: &[], callees: FN_292_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_c511a81c728b, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_c511a81c728b_step), globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_99e64eee5d68, step: None, globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_386fc76c927a, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_386fc76c927a_step), globals: &[], callees: FN_294_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e3c76975f3b3, step: None, globals: &[], callees: FN_207_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fb11afb39efe, step: None, globals: &[], callees: FN_293_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_aa8df30830fe, step: None, globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ec29e509ed1f, step: None, globals: &[], callees: FN_253_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d_step), globals: &[], callees: FN_251_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_d65cb2730dbe, step: None, globals: &[], callees: FN_285_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_8591e361d0a4, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_8591e361d0a4_step), globals: &[], callees: FN_283_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2c30a2bae54, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2c30a2bae54_step), globals: &[], callees: FN_282_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_7bfc2c7debb1, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_7bfc2c7debb1_step), globals: &[], callees: FN_281_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f431ae52eb8, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f431ae52eb8_step), globals: &[], callees: FN_246_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_73a7189cf072, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_895d6a23e2c0, step: None, globals: &[], callees: FN_271_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_442f595c3b57, step: None, globals: &[], callees: FN_245_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0333c7af5136, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86_step), globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_cbbff01c35f8, step: None, globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_dfe71ad71480, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_dfe71ad71480_step), globals: &[], callees: FN_273_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_07b48fdaec56, step: None, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_4f6b6ae79126, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_4f6b6ae79126_step), globals: &[], callees: FN_295_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_dcf85edc6eef, step: None, globals: &[], callees: FN_300_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da2266d64bd1, step: None, globals: FN_77_GLOBALS, callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_bc264705c688, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_bc264705c688_step), globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_84f13683107c, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c0b1d2e9eb84, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4ebea1e04c9c, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_de541e425a12, step: None, globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_441ac2b13f1f, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_441ac2b13f1f_step), globals: &[], callees: FN_302_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d_step), globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e_step), globals: &[], callees: FN_279_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e707f6501dd7, step: None, globals: &[], callees: FN_218_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a_step), globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_05837f80cfc9, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a7e73fa05f05, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5c06f1814f81, step: None, globals: &[], callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8ba6a77ef47c, step: None, globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94_step), globals: FN_122_GLOBALS, callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5b9a8ea9dc49, step: None, globals: FN_123_GLOBALS, callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4f67b78c75ce, step: None, globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_59e94571c701, step: None, globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7b2c35be9d49, step: None, globals: &[], callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_74a9fa2bfe0a, step: None, globals: FN_134_GLOBALS, callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4fbf59feb15f, step: None, globals: FN_135_GLOBALS, callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd26bdb27e07, step: None, globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2e4d9f5b106a, step: None, globals: FN_151_GLOBALS, callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705_step), globals: &[], callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_98dff3b8d075, step: None, globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6d4f85b73052, step: None, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b877ff870bd7, step: None, globals: &[], callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c98619de64a4, step: None, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_194959f8417c, step: None, globals: &[], callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_932fef2939d1, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_09800fe9ca29, step: None, globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5_step), globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67_step), globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b_step), globals: FN_182_GLOBALS, callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388_step), globals: &[], callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f_step), globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3d62550f8c7b, step: None, globals: &[], callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_7b2673a6e437, step: None, globals: &[], callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_177e46f9a897, step: None, globals: FN_187_GLOBALS, callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9aaed9dd0ad1, step: None, globals: FN_188_GLOBALS, callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8f8506d6df3c, step: None, globals: &[], callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50_step), globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4d14c603695c, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ccb2b153e0b3, step: None, globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_be58059b2040, step: None, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_846a1e62d517, step: None, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_09762e05b0c5, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_12983fbfe9a4, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_ed118a1656df, step: None, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_abd076428b0a, step: None, globals: &[], callees: FN_298_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_32a0d4d3ef30, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2695be77262d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa4006f5049a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_832b4bcc69ce, step: None, globals: &[], callees: FN_368_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_a07e8e24d23d, step: None, globals: &[], callees: FN_373_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_377_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3703e1ea6014, step: None, globals: &[], callees: FN_42_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0853b9f4a1b3, step: None, globals: &[], callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0853b9f4a1b3, step: None, globals: &[], callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_6ab7da588dbe, step: None, globals: &[], callees: FN_299_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_069bfa53719d, step: None, globals: &[], callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e543f68ef40c, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e543f68ef40c_step), globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9cfc53e27b92, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_dc76c533e5c1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_dc76c533e5c1_step), globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c2f490ba8f53, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c2f490ba8f53_step), globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_eacfda1d67ff, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_031e795b1926, step: None, globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_c44a21b31e3f, step: None, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_59d298e90968, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_59d298e90968_step), globals: &[], callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_371_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6a416ba3c780, step: None, globals: &[], callees: FN_223_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_32f4754fd584, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_380_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b7aa7a0cf1a, step: None, globals: &[], callees: FN_90_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8d2498732f32, step: None, globals: &[], callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_167630576857, step: None, globals: &[], callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_84d4570a52b5, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d270031700ca, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2bd2a6484e4c, step: None, globals: &[], callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f05c740771f1, step: None, globals: &[], callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_591757d01125, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5403bf57dcc5, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d32e82123751, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8fb4d43ce770, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5606f59d90e1, step: None, globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_83524e516c8f, step: None, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_39282a7f20e8, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_050c71bf3dac, step: None, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3af064485a6d, step: None, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_892a13580cac, step: None, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0c9da71476d6, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_a33e0fe109a3, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b1bc25a5822, step: None, globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0d4d98c86388, step: None, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_2b44aaeb597d, step: None, globals: &[], callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_354_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_051d0f6d698c, step: None, globals: &[], callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_78390cdd8efa, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ec74ceeb9093, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_ec74ceeb9093_step), globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e0e0478da93c, step: None, globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_f9883dba1401, step: None, globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_367_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0ad35ae415c3, step: None, globals: &[], callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e35c60480e6f, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311_step), globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0f10e0a30bb9, step: None, globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae102363b7e9, step: None, globals: FN_64_GLOBALS, callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_57f7b3f30fad, step: None, globals: &[], callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_917f968a4d01, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_afc9c260653b, step: None, globals: &[], callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ecbcd2f7b6b1, step: None, globals: &[], callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f951fcb23ee0, step: None, globals: &[], callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_c92a071e62eb, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4c16c9740699, step: None, globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_01311bf54532, step: None, globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_75975c09d77c, step: None, globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_353248f84b3c, step: None, globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_43a93d340228, step: None, globals: &[], callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_91724bba92b0, step: None, globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8784b6b05afe, step: None, globals: FN_101_GLOBALS, callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3de003086be6, step: None, globals: FN_102_GLOBALS, callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ad3879a41b90, step: None, globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ba147d615bd8, step: None, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_105_GLOBALS, callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_106_GLOBALS, callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_107_GLOBALS, callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074_step), globals: FN_117_GLOBALS, callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8_step), globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5d1809e7ac76, step: None, globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5065397f1541, step: None, globals: FN_139_GLOBALS, callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3739361f4d86, step: None, globals: &[], callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8450c6613461, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d665406e3926, step: None, globals: &[], callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bb49ba0df57a, step: None, globals: FN_154_GLOBALS, callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8_step), globals: &[], callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab_step), globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64_step), globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e8d866d5258f, step: None, globals: FN_160_GLOBALS, callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_425cd097561c, step: None, globals: FN_161_GLOBALS, callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7_step), globals: FN_162_GLOBALS, callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_163_GLOBALS, callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_164_GLOBALS, callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1_step), globals: FN_165_GLOBALS, callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_166_GLOBALS, callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_167_GLOBALS, callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c36970612d37, step: None, globals: FN_177_GLOBALS, callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f_step), globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a82d411b4c2d, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_76503d988970, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2695469eab4, step: None, globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f4087bcf2a4, step: None, globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_bba75311b2b1, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_860b3ebc007e, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_752942e57b0b, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_73a9d0626920, step: None, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_74bd4d312fe0, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2bbffb5eaf8, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_39af1a6240b9, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_bbc02387632d, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_8501d18d06be, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_8501d18d06be_step), globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a30547cd5538, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_23b88098f7d7, step: None, globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fa3927e9843b, step: None, globals: &[], callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_7c83684e8043, step: None, globals: &[], callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_53d4c1e4f00f, step: None, globals: &[], callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_3ca377a075ca, step: None, globals: &[], callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_60037c6cca48, step: None, globals: &[], callees: FN_261_CALLEES },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b61d7618895a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b2486a3e1acb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d5f23a9f3513, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_1_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1905e0e59aa1, step: None, globals: &[], callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_379_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e02f22d19586, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9_step), globals: &[], callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_edef68562519, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1cb2594471c2, step: None, globals: FN_153_GLOBALS, callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7_step), globals: &[], callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ccb73782b634, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_ccb73782b634_step), globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_865afc4e958b, step: None, globals: &[], callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_370_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d065510bc248, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_d065510bc248_step), globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a2b8a12efcb9, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_67ca762420fc, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_67ca762420fc_step), globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_381_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_031f3de91df6, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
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
    sig_p_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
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
    (2229905u128, [0xbc, 0x00, 0xa3, 0xea, 0x29, 0x90, 0x07, 0xb0, 0x9c, 0xb1, 0x6c, 0x4c, 0x9b, 0x05, 0x04, 0xce, 0xb3, 0x7f, 0x34, 0x64, 0xce, 0x06, 0xac, 0xdb, 0x01, 0xcb, 0x8b, 0x51, 0x3f, 0xb6, 0xeb, 0x99]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_88792/f1681@l8589994023",
    accounting_version: 2u32,
    wasm_sha256: [0x68, 0xd2, 0xf9, 0xfe, 0xda, 0x10, 0xac, 0x34, 0xc3, 0x44, 0xf7, 0x0e, 0x91, 0x12, 0xb0, 0xec, 0x79, 0xa3, 0x0f, 0xb2, 0x70, 0x50, 0x66, 0x54, 0x86, 0x29, 0xf4, 0x86, 0x34, 0x59, 0xad, 0x2b],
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
const FN_0_CALLEES: &[usize] = &[92usize];
const FN_1_CALLEES: &[usize] = &[0usize, 92usize];
const FN_2_CALLEES: &[usize] = &[0usize, 92usize];
const FN_3_CALLEES: &[usize] = &[0usize, 92usize];
const FN_4_CALLEES: &[usize] = &[0usize, 92usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 92usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 10usize, 92usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 11usize, 92usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 92usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 12usize, 92usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 2usize, 92usize];
const FN_12_CALLEES: &[usize] = &[0usize, 110usize];
const FN_13_CALLEES: &[usize] = &[0usize, 110usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 92usize];
const FN_19_CALLEES: &[usize] = &[0usize, 92usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 92usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 110usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 92usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 92usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 92usize];
const FN_29_CALLEES: &[usize] = &[0usize, 92usize];
const FN_30_CALLEES: &[usize] = &[0usize, 92usize];
const FN_31_CALLEES: &[usize] = &[0usize, 92usize];
const FN_32_CALLEES: &[usize] = &[0usize, 92usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 111usize, 0usize, 92usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 111usize, 1usize, 92usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 92usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 92usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 111usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 111usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 112usize];
const FN_40_CALLEES: &[usize] = &[0usize, 112usize];
const FN_41_CALLEES: &[usize] = &[0usize, 112usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 111usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 111usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 110usize, 92usize, 2usize, 93usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 113usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 92usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 92usize];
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
const FN_57_CALLEES: &[usize] = &[0usize, 92usize];
const FN_58_CALLEES: &[usize] = &[0usize, 92usize];
const FN_59_CALLEES: &[usize] = &[0usize, 0usize];
const FN_60_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_61_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_62_CALLEES: &[usize] = &[0usize, 92usize];
const FN_63_CALLEES: &[usize] = &[0usize, 14usize];
const FN_64_CALLEES: &[usize] = &[0usize];
const FN_65_GLOBALS: &[usize] = &[15usize];
const FN_65_CALLEES: &[usize] = &[0usize, 18usize, 2usize, 10usize];
const FN_66_CALLEES: &[usize] = &[0usize];
const FN_67_GLOBALS: &[usize] = &[15usize];
const FN_67_CALLEES: &[usize] = &[0usize, 20usize, 2usize, 10usize];
const FN_68_CALLEES: &[usize] = &[0usize, 13usize, 9usize, 111usize, 112usize, 1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 11usize, 13usize, 114usize, 0usize, 111usize, 112usize, 13usize, 9usize, 20usize, 94usize, 115usize];
const FN_70_CALLEES: &[usize] = &[0usize, 1usize, 9usize, 0usize, 95usize];
const FN_71_CALLEES: &[usize] = &[0usize, 9usize, 11usize, 13usize, 0usize, 0usize, 95usize];
const FN_72_CALLEES: &[usize] = &[0usize, 2usize, 92usize, 22usize, 116usize, 1usize, 117usize, 118usize, 119usize, 0usize, 19usize, 17usize, 114usize, 112usize, 2usize, 12usize, 1usize];
const FN_73_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 22usize, 116usize, 92usize, 14usize, 120usize, 121usize, 118usize, 1usize, 0usize, 95usize];
const FN_74_CALLEES: &[usize] = &[0usize, 19usize, 14usize, 92usize];
const FN_75_CALLEES: &[usize] = &[0usize, 25usize, 14usize, 92usize];
const FN_76_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 14usize, 14usize, 22usize, 16usize, 19usize, 20usize, 95usize];
const FN_77_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 14usize, 14usize, 19usize, 95usize];
const FN_78_GLOBALS: &[usize] = &[8usize];
const FN_78_CALLEES: &[usize] = &[0usize, 110usize, 14usize, 15usize, 92usize, 13usize, 14usize, 14usize, 10usize, 112usize, 15usize, 20usize, 2usize, 23usize, 95usize];
const FN_79_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_80_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_81_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 14usize, 14usize, 2usize, 16usize, 22usize, 119usize, 112usize, 115usize, 2usize, 95usize];
const FN_82_CALLEES: &[usize] = &[0usize, 19usize];
const FN_83_CALLEES: &[usize] = &[0usize, 24usize, 19usize, 1usize];
const FN_84_CALLEES: &[usize] = &[0usize, 24usize, 28usize, 0usize];
const FN_85_CALLEES: &[usize] = &[0usize, 2usize, 92usize, 24usize, 19usize, 1usize];
const FN_86_CALLEES: &[usize] = &[0usize, 24usize, 19usize, 92usize, 9usize, 1usize, 95usize, 11usize, 13usize];
const FN_87_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 92usize, 24usize, 19usize, 13usize, 95usize, 14usize];
const FN_88_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 24usize, 19usize, 20usize, 21usize, 9usize, 95usize, 111usize, 94usize, 13usize];
const FN_89_GLOBALS: &[usize] = &[8usize];
const FN_89_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 92usize, 19usize, 0usize, 17usize];
const FN_90_CALLEES: &[usize] = &[0usize, 24usize, 19usize, 92usize, 1usize, 5usize, 29usize, 9usize, 95usize, 111usize, 94usize, 115usize, 119usize, 13usize];
const FN_91_CALLEES: &[usize] = &[0usize, 22usize, 116usize, 117usize, 118usize, 119usize];
const FN_92_CALLEES: &[usize] = &[0usize, 92usize, 0usize, 122usize, 9usize, 22usize, 17usize, 0usize, 95usize];
const FN_93_CALLEES: &[usize] = &[0usize, 92usize];
const FN_94_CALLEES: &[usize] = &[0usize, 92usize];
const FN_95_CALLEES: &[usize] = &[0usize, 0usize];
const FN_96_CALLEES: &[usize] = &[0usize];
const FN_97_CALLEES: &[usize] = &[0usize, 92usize];
const FN_98_CALLEES: &[usize] = &[0usize, 3usize];
const FN_99_CALLEES: &[usize] = &[0usize, 92usize];
const FN_100_CALLEES: &[usize] = &[0usize, 92usize];
const FN_101_CALLEES: &[usize] = &[0usize, 92usize];
const FN_102_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_102_CALLEES: &[usize] = &[0usize, 31usize, 92usize];
const FN_103_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_103_CALLEES: &[usize] = &[0usize, 33usize, 92usize, 32usize];
const FN_104_GLOBALS: &[usize] = &[1usize];
const FN_104_CALLEES: &[usize] = &[0usize, 92usize];
const FN_105_GLOBALS: &[usize] = &[1usize];
const FN_105_CALLEES: &[usize] = &[0usize, 39usize, 92usize, 15usize];
const FN_106_GLOBALS: &[usize] = &[1usize];
const FN_106_CALLEES: &[usize] = &[0usize, 92usize];
const FN_107_GLOBALS: &[usize] = &[1usize];
const FN_107_CALLEES: &[usize] = &[0usize, 10usize, 92usize];
const FN_108_GLOBALS: &[usize] = &[1usize];
const FN_108_CALLEES: &[usize] = &[0usize, 11usize, 92usize];
const FN_109_CALLEES: &[usize] = &[0usize, 123usize];
const FN_110_CALLEES: &[usize] = &[0usize, 123usize];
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
const FN_120_CALLEES: &[usize] = &[0usize, 123usize, 92usize, 44usize];
const FN_121_CALLEES: &[usize] = &[0usize, 46usize];
const FN_122_CALLEES: &[usize] = &[0usize, 47usize];
const FN_123_GLOBALS: &[usize] = &[16usize];
const FN_123_CALLEES: &[usize] = &[0usize, 123usize, 45usize, 11usize, 8usize, 33usize, 0usize, 3usize];
const FN_124_GLOBALS: &[usize] = &[16usize, 19usize, 18usize];
const FN_124_CALLEES: &[usize] = &[0usize, 123usize];
const FN_125_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_125_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 92usize];
const FN_126_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 50usize, 47usize, 92usize];
const FN_127_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_127_CALLEES: &[usize] = &[0usize, 51usize, 48usize, 92usize];
const FN_128_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize, 1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 123usize, 92usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_129_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize];
const FN_129_CALLEES: &[usize] = &[0usize, 123usize, 92usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_130_CALLEES: &[usize] = &[0usize, 57usize, 33usize, 92usize, 46usize, 47usize];
const FN_131_CALLEES: &[usize] = &[0usize, 92usize];
const FN_132_CALLEES: &[usize] = &[0usize, 92usize];
const FN_133_CALLEES: &[usize] = &[0usize, 92usize];
const FN_134_CALLEES: &[usize] = &[0usize, 92usize];
const FN_135_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_135_CALLEES: &[usize] = &[0usize, 92usize, 32usize, 19usize, 31usize];
const FN_136_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_136_CALLEES: &[usize] = &[0usize, 92usize, 0usize, 111usize, 1usize, 2usize];
const FN_137_CALLEES: &[usize] = &[0usize, 32usize, 9usize];
const FN_138_CALLEES: &[usize] = &[0usize, 32usize, 10usize];
const FN_139_CALLEES: &[usize] = &[0usize, 32usize, 11usize];
const FN_140_GLOBALS: &[usize] = &[19usize];
const FN_140_CALLEES: &[usize] = &[0usize, 123usize];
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
const FN_151_CALLEES: &[usize] = &[0usize, 2usize, 25usize, 1usize];
const FN_152_GLOBALS: &[usize] = &[21usize];
const FN_152_CALLEES: &[usize] = &[0usize, 53usize, 92usize];
const FN_153_CALLEES: &[usize] = &[0usize];
const FN_154_GLOBALS: &[usize] = &[21usize];
const FN_154_CALLEES: &[usize] = &[0usize, 10usize, 0usize, 92usize];
const FN_155_GLOBALS: &[usize] = &[21usize];
const FN_155_CALLEES: &[usize] = &[0usize, 92usize];
const FN_156_CALLEES: &[usize] = &[0usize, 55usize];
const FN_157_CALLEES: &[usize] = &[0usize, 10usize, 0usize, 92usize, 73usize];
const FN_158_CALLEES: &[usize] = &[0usize, 45usize, 57usize, 33usize, 73usize];
const FN_159_CALLEES: &[usize] = &[0usize, 5usize, 73usize, 1usize];
const FN_160_CALLEES: &[usize] = &[0usize, 6usize];
const FN_161_GLOBALS: &[usize] = &[8usize];
const FN_161_CALLEES: &[usize] = &[0usize, 92usize, 25usize, 1usize, 0usize];
const FN_162_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_162_CALLEES: &[usize] = &[0usize, 92usize, 60usize];
const FN_163_GLOBALS: &[usize] = &[16usize, 1usize, 19usize];
const FN_163_CALLEES: &[usize] = &[0usize, 60usize, 92usize, 0usize, 110usize, 37usize, 46usize];
const FN_164_GLOBALS: &[usize] = &[1usize];
const FN_164_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 2usize];
const FN_165_GLOBALS: &[usize] = &[1usize];
const FN_165_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 3usize];
const FN_166_GLOBALS: &[usize] = &[1usize];
const FN_166_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 4usize];
const FN_167_GLOBALS: &[usize] = &[1usize];
const FN_167_CALLEES: &[usize] = &[0usize, 62usize, 92usize, 39usize];
const FN_168_GLOBALS: &[usize] = &[1usize];
const FN_168_CALLEES: &[usize] = &[0usize, 62usize, 92usize, 40usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 23usize, 1usize, 10usize, 1usize, 0usize, 15usize, 95usize, 73usize];
const FN_170_CALLEES: &[usize] = &[0usize, 2usize, 25usize];
const FN_171_CALLEES: &[usize] = &[0usize, 75usize, 96usize];
const FN_172_CALLEES: &[usize] = &[0usize, 124usize];
const FN_173_CALLEES: &[usize] = &[0usize, 124usize];
const FN_174_CALLEES: &[usize] = &[0usize, 76usize];
const FN_175_CALLEES: &[usize] = &[0usize, 76usize];
const FN_176_CALLEES: &[usize] = &[0usize, 76usize];
const FN_177_CALLEES: &[usize] = &[0usize, 76usize];
const FN_178_GLOBALS: &[usize] = &[21usize];
const FN_178_CALLEES: &[usize] = &[0usize, 54usize, 92usize];
const FN_179_CALLEES: &[usize] = &[0usize, 92usize];
const FN_180_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 25usize, 10usize, 15usize, 0usize, 95usize];
const FN_181_CALLEES: &[usize] = &[0usize, 14usize, 25usize, 1usize, 2usize, 10usize, 15usize, 95usize, 53usize];
const FN_182_CALLEES: &[usize] = &[0usize, 92usize, 1usize, 26usize, 25usize, 23usize, 0usize, 10usize, 1usize, 0usize, 95usize, 53usize];
const FN_183_GLOBALS: &[usize] = &[21usize];
const FN_183_CALLEES: &[usize] = &[0usize, 83usize, 73usize, 75usize, 84usize];
const FN_184_CALLEES: &[usize] = &[0usize, 68usize, 86usize];
const FN_185_CALLEES: &[usize] = &[0usize, 85usize, 73usize];
const FN_186_CALLEES: &[usize] = &[0usize, 23usize, 2usize, 25usize];
const FN_187_CALLEES: &[usize] = &[0usize, 75usize, 92usize, 25usize, 26usize, 2usize, 1usize, 10usize, 1usize, 95usize, 53usize, 1usize, 111usize, 0usize, 0usize, 126usize, 23usize, 127usize, 89usize];
const FN_188_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_188_CALLEES: &[usize] = &[0usize, 54usize, 92usize, 90usize, 73usize];
const FN_189_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_189_CALLEES: &[usize] = &[0usize, 54usize, 92usize, 90usize, 73usize];
const FN_190_CALLEES: &[usize] = &[0usize, 92usize, 69usize, 86usize, 92usize];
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
const FN_204_CALLEES: &[usize] = &[0usize, 0usize, 92usize];
const FN_205_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_206_CALLEES: &[usize] = &[0usize, 92usize];
const FN_207_CALLEES: &[usize] = &[0usize, 92usize];
const FN_208_CALLEES: &[usize] = &[0usize, 92usize];
const FN_209_CALLEES: &[usize] = &[0usize, 0usize, 92usize, 1usize, 0usize];
const FN_210_CALLEES: &[usize] = &[0usize, 92usize, 1usize];
const FN_211_CALLEES: &[usize] = &[0usize, 14usize, 14usize];
const FN_212_CALLEES: &[usize] = &[0usize, 15usize, 14usize];
const FN_213_CALLEES: &[usize] = &[0usize, 1usize];
const FN_214_CALLEES: &[usize] = &[0usize, 25usize, 16usize];
const FN_215_CALLEES: &[usize] = &[0usize, 38usize, 16usize];
const FN_216_CALLEES: &[usize] = &[0usize, 26usize, 16usize];
const FN_217_CALLEES: &[usize] = &[0usize, 4usize, 6usize];
const FN_218_CALLEES: &[usize] = &[0usize, 2usize, 16usize];
const FN_219_CALLEES: &[usize] = &[0usize, 1usize, 16usize];
const FN_220_CALLEES: &[usize] = &[0usize, 92usize, 9usize, 11usize, 128usize, 13usize, 2usize, 27usize, 95usize];
const FN_221_CALLEES: &[usize] = &[0usize, 5usize, 1usize, 0usize, 92usize, 8usize, 129usize];
const FN_222_CALLEES: &[usize] = &[0usize, 9usize, 13usize, 24usize, 11usize, 0usize, 1usize, 95usize];
const FN_223_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 14usize, 24usize, 39usize, 16usize, 1usize];
const FN_224_CALLEES: &[usize] = &[0usize, 1usize, 24usize, 19usize, 1usize];
const FN_225_CALLEES: &[usize] = &[0usize, 1usize, 24usize, 19usize, 1usize, 92usize];
const FN_226_CALLEES: &[usize] = &[0usize, 1usize, 24usize, 19usize, 0usize, 92usize, 1usize, 2usize];
const FN_227_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 92usize];
const FN_228_CALLEES: &[usize] = &[0usize, 1usize, 24usize, 19usize, 9usize, 0usize, 92usize, 2usize];
const FN_229_CALLEES: &[usize] = &[0usize, 1usize, 5usize, 29usize, 92usize];
const FN_230_CALLEES: &[usize] = &[0usize, 0usize, 24usize, 21usize, 1usize, 1usize, 19usize, 13usize, 4usize, 14usize, 95usize, 92usize];
const FN_231_CALLEES: &[usize] = &[0usize, 1usize, 24usize, 20usize, 19usize];
const FN_232_CALLEES: &[usize] = &[0usize, 1usize, 24usize, 19usize, 1usize, 2usize, 14usize];
const FN_233_CALLEES: &[usize] = &[0usize, 1usize, 24usize, 1usize, 20usize, 21usize, 72usize, 92usize, 19usize, 0usize, 1usize, 11usize, 2usize, 13usize, 14usize, 95usize, 10usize];
const FN_234_CALLEES: &[usize] = &[0usize, 92usize, 130usize];
const FN_235_CALLEES: &[usize] = &[0usize];
const FN_236_CALLEES: &[usize] = &[0usize];
const FN_237_CALLEES: &[usize] = &[0usize];
const FN_238_CALLEES: &[usize] = &[0usize, 1usize, 24usize, 19usize, 1usize, 92usize, 1usize, 5usize, 0usize, 1usize, 0usize, 6usize, 4usize, 9usize, 76usize, 14usize, 13usize, 14usize, 95usize, 11usize, 13usize, 2usize, 0usize, 10usize, 10usize, 8usize, 16usize, 2usize, 77usize, 78usize, 79usize, 72usize];
const FN_239_CALLEES: &[usize] = &[0usize, 0usize, 7usize, 8usize, 14usize, 9usize, 13usize, 1usize, 24usize, 19usize, 1usize, 92usize, 14usize, 15usize, 95usize, 2usize];
const FN_240_CALLEES: &[usize] = &[0usize, 1usize, 24usize, 19usize, 1usize, 5usize, 6usize, 14usize, 11usize, 13usize, 2usize, 0usize, 10usize, 9usize, 8usize, 4usize];
const FN_241_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 24usize, 19usize, 1usize, 2usize];
const FN_242_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 24usize, 19usize, 1usize, 12usize, 75usize, 0usize, 13usize, 10usize, 9usize, 14usize, 95usize];
const FN_243_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 13usize, 1usize, 24usize, 19usize, 1usize, 7usize, 8usize, 9usize, 14usize, 92usize, 14usize, 95usize, 3usize, 2usize, 21usize];
const FN_244_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 13usize, 1usize, 24usize, 19usize, 1usize, 7usize, 8usize, 14usize, 9usize, 92usize, 14usize, 95usize, 72usize, 15usize, 16usize];
const FN_245_CALLEES: &[usize] = &[0usize, 131usize];
const FN_246_CALLEES: &[usize] = &[0usize, 104usize, 28usize, 131usize, 1usize, 92usize, 14usize];
const FN_247_CALLEES: &[usize] = &[0usize, 7usize, 0usize, 4usize];
const FN_248_CALLEES: &[usize] = &[0usize, 104usize, 28usize, 131usize, 1usize, 92usize, 14usize];
const FN_249_CALLEES: &[usize] = &[0usize, 28usize, 117usize, 1usize, 92usize, 8usize, 129usize, 14usize];
const FN_250_CALLEES: &[usize] = &[0usize, 117usize, 92usize];
const FN_251_CALLEES: &[usize] = &[0usize, 117usize, 24usize, 92usize];
const FN_252_CALLEES: &[usize] = &[0usize, 3usize, 6usize, 24usize, 0usize, 4usize, 2usize, 0usize];
const FN_253_CALLEES: &[usize] = &[0usize, 117usize, 2usize, 1usize, 0usize, 24usize, 1usize, 118usize, 120usize, 121usize, 132usize, 0usize];
const FN_254_CALLEES: &[usize] = &[0usize, 117usize, 3usize, 0usize, 1usize, 0usize, 2usize, 24usize, 0usize, 0usize, 1usize, 0usize];
const FN_255_CALLEES: &[usize] = &[0usize, 24usize, 131usize, 10usize, 92usize, 1usize, 130usize, 121usize, 133usize, 128usize];
const FN_256_CALLEES: &[usize] = &[0usize, 121usize, 73usize, 120usize, 13usize, 117usize, 14usize, 95usize, 92usize, 0usize];
const FN_257_CALLEES: &[usize] = &[0usize, 117usize, 73usize, 24usize, 118usize, 1usize];
const FN_258_CALLEES: &[usize] = &[0usize, 24usize, 4usize, 1usize];
const FN_259_CALLEES: &[usize] = &[0usize, 117usize, 120usize, 121usize, 132usize, 1usize, 1usize];
const FN_260_CALLEES: &[usize] = &[0usize];
const FN_261_CALLEES: &[usize] = &[0usize, 20usize, 92usize, 134usize, 0usize, 11usize, 16usize, 117usize, 24usize, 9usize, 95usize];
const FN_262_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 0usize, 1usize];
const FN_263_CALLEES: &[usize] = &[0usize, 17usize, 13usize, 24usize, 10usize, 130usize, 1usize, 18usize, 14usize, 92usize, 73usize, 95usize, 131usize, 1usize, 117usize, 0usize, 28usize, 6usize, 135usize, 5usize, 8usize, 129usize, 90usize, 29usize, 30usize, 2usize, 16usize];
const FN_264_CALLEES: &[usize] = &[0usize, 120usize, 121usize];
const FN_265_CALLEES: &[usize] = &[0usize, 120usize, 121usize];
const FN_266_CALLEES: &[usize] = &[0usize, 117usize];
const FN_267_CALLEES: &[usize] = &[0usize, 136usize, 117usize, 24usize, 82usize, 120usize, 121usize];
const FN_268_CALLEES: &[usize] = &[0usize, 117usize, 136usize];
const FN_269_CALLEES: &[usize] = &[0usize, 117usize, 136usize];
const FN_270_CALLEES: &[usize] = &[0usize, 131usize, 2usize, 24usize, 130usize, 117usize];
const FN_271_CALLEES: &[usize] = &[0usize, 24usize, 106usize, 1usize];
const FN_272_CALLEES: &[usize] = &[0usize, 24usize, 131usize, 108usize, 10usize, 92usize, 1usize, 2usize, 130usize, 73usize, 112usize, 117usize];
const FN_273_CALLEES: &[usize] = &[0usize, 73usize];
const FN_274_CALLEES: &[usize] = &[0usize, 117usize, 73usize, 84usize, 103usize, 24usize, 1usize, 13usize, 14usize, 95usize, 92usize, 2usize, 120usize, 121usize, 1usize, 137usize, 107usize, 83usize, 81usize, 105usize, 0usize, 118usize, 130usize];
const FN_275_CALLEES: &[usize] = &[0usize, 117usize];
const FN_276_CALLEES: &[usize] = &[0usize, 117usize];
const FN_277_CALLEES: &[usize] = &[0usize, 117usize, 0usize, 0usize, 16usize];
const FN_278_CALLEES: &[usize] = &[0usize, 85usize, 0usize, 0usize, 16usize];
const FN_279_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 6usize, 0usize];
const FN_280_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 85usize, 0usize];
const FN_281_CALLEES: &[usize] = &[0usize, 1usize, 6usize];
const FN_282_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_283_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_284_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_285_CALLEES: &[usize] = &[0usize, 121usize, 117usize, 120usize];
const FN_286_CALLEES: &[usize] = &[0usize, 74usize, 1usize, 0usize, 3usize, 2usize, 0usize, 29usize, 0usize, 3usize, 0usize, 16usize];
const FN_287_CALLEES: &[usize] = &[0usize, 3usize, 117usize, 105usize, 0usize, 121usize, 1usize, 85usize, 2usize, 0usize, 74usize, 6usize, 83usize, 12usize, 0usize, 0usize, 0usize, 16usize, 0usize, 3usize, 1usize];
const FN_288_CALLEES: &[usize] = &[0usize, 3usize, 117usize, 0usize, 1usize, 121usize, 0usize, 74usize, 85usize, 2usize, 6usize, 12usize, 10usize, 1usize, 0usize, 3usize, 0usize];
const FN_289_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 117usize, 74usize, 0usize, 6usize, 121usize, 0usize, 111usize, 1usize, 0usize, 0usize, 0usize, 85usize, 2usize, 83usize, 12usize, 0usize, 1usize, 0usize, 0usize, 0usize, 16usize, 3usize, 10usize, 11usize, 86usize, 24usize, 1usize];
const FN_290_CALLEES: &[usize] = &[0usize, 3usize, 117usize, 0usize, 74usize, 1usize, 0usize, 6usize, 0usize, 2usize, 12usize, 0usize, 3usize, 1usize, 24usize, 0usize];
const FN_291_CALLEES: &[usize] = &[0usize, 24usize, 130usize, 1usize];
const FN_292_CALLEES: &[usize] = &[0usize, 24usize, 130usize, 1usize];
const FN_293_CALLEES: &[usize] = &[0usize, 1usize, 136usize, 1usize, 1usize, 0usize, 6usize, 12usize, 0usize, 92usize, 137usize, 0usize];
const FN_294_CALLEES: &[usize] = &[0usize, 117usize, 3usize, 0usize, 27usize, 16usize, 1usize, 0usize, 0usize, 24usize, 1usize, 0usize, 0usize, 1usize, 7usize, 6usize, 92usize, 5usize, 2usize, 13usize, 3usize, 14usize, 95usize, 1usize, 0usize, 4usize, 130usize, 0usize, 137usize, 1usize, 0usize, 0usize, 0usize, 0usize, 118usize, 16usize, 1usize, 87usize, 0usize, 6usize, 1usize, 74usize, 12usize, 2usize, 106usize, 10usize, 1usize, 109usize, 3usize, 5usize, 0usize, 1usize, 2usize];
const FN_295_CALLEES: &[usize] = &[0usize, 1usize, 117usize, 1usize, 3usize, 5usize, 0usize, 6usize, 13usize, 92usize, 14usize, 73usize, 0usize, 95usize];
const FN_296_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 1usize, 3usize, 5usize, 6usize, 0usize, 2usize, 73usize, 92usize, 1usize, 0usize, 14usize, 95usize, 24usize, 2usize, 1usize, 8usize, 130usize, 7usize, 16usize];
const FN_297_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 24usize, 19usize, 18usize, 14usize, 19usize, 95usize];
const FN_298_CALLEES: &[usize] = &[0usize, 88usize, 80usize, 13usize, 24usize, 1usize, 2usize, 16usize, 1usize, 95usize];
const FN_299_CALLEES: &[usize] = &[0usize, 117usize, 24usize, 92usize, 73usize];
const FN_300_CALLEES: &[usize] = &[0usize, 24usize, 130usize, 1usize];
const FN_301_CALLEES: &[usize] = &[0usize, 117usize, 1usize, 12usize, 0usize, 0usize];
const FN_302_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 24usize, 19usize, 1usize, 9usize, 4usize, 6usize, 5usize, 2usize, 10usize, 0usize, 92usize, 0usize, 14usize, 1usize, 95usize];
const FN_303_CALLEES: &[usize] = &[0usize, 117usize, 24usize, 92usize, 130usize, 73usize, 13usize, 14usize, 95usize];
const FN_304_CALLEES: &[usize] = &[0usize, 92usize, 2usize, 1usize, 22usize, 120usize, 121usize, 128usize, 118usize];
const FN_305_CALLEES: &[usize] = &[0usize, 71usize];
const FN_306_CALLEES: &[usize] = &[92usize];
const FN_324_CALLEES: &[usize] = &[92usize];
const FN_334_CALLEES: &[usize] = &[92usize];
const FN_335_CALLEES: &[usize] = &[92usize];
const FN_338_CALLEES: &[usize] = &[92usize];
const FN_339_CALLEES: &[usize] = &[92usize];
const FN_341_CALLEES: &[usize] = &[92usize];
const FN_343_CALLEES: &[usize] = &[92usize];
const FN_345_CALLEES: &[usize] = &[92usize];
const FN_350_CALLEES: &[usize] = &[92usize];
const FN_353_CALLEES: &[usize] = &[125usize];
const FN_355_CALLEES: &[usize] = &[92usize];
const FN_362_CALLEES: &[usize] = &[92usize];
const FN_368_CALLEES: &[usize] = &[92usize];
const FN_369_CALLEES: &[usize] = &[92usize];
const FN_370_CALLEES: &[usize] = &[92usize];
const FN_371_CALLEES: &[usize] = &[92usize];
const FN_372_CALLEES: &[usize] = &[92usize];
const FN_373_CALLEES: &[usize] = &[136usize];
const FN_374_CALLEES: &[usize] = &[117usize, 135usize];
const FN_378_CALLEES: &[usize] = &[92usize];
const FN_380_CALLEES: &[usize] = &[92usize];
const FN_381_CALLEES: &[usize] = &[92usize];
const FN_382_CALLEES: &[usize] = &[0usize, 92usize, 91usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_96cdc31491a4, step: None, globals: &[], callees: FN_290_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0360b08fd203, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4_step), globals: &[], callees: FN_293_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_c511a81c728b, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_c511a81c728b_step), globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_99e64eee5d68, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_386fc76c927a, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_386fc76c927a_step), globals: &[], callees: FN_295_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e3c76975f3b3, step: None, globals: &[], callees: FN_208_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fb11afb39efe, step: None, globals: &[], callees: FN_294_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_aa8df30830fe, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ec29e509ed1f, step: None, globals: &[], callees: FN_254_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d_step), globals: &[], callees: FN_252_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_d65cb2730dbe, step: None, globals: &[], callees: FN_286_CALLEES },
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
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_442f595c3b57, step: None, globals: &[], callees: FN_246_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0333c7af5136, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86_step), globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_cbbff01c35f8, step: None, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_dfe71ad71480, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_dfe71ad71480_step), globals: &[], callees: FN_274_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_07b48fdaec56, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_4f6b6ae79126, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_4f6b6ae79126_step), globals: &[], callees: FN_296_CALLEES },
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
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d_step), globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e_step), globals: &[], callees: FN_280_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_32a0d4d3ef30, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2695be77262d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa4006f5049a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_832b4bcc69ce, step: None, globals: &[], callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_373_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_a07e8e24d23d, step: None, globals: &[], callees: FN_374_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_378_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_372_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6a416ba3c780, step: None, globals: &[], callees: FN_224_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_32f4754fd584, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_381_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_167630576857, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_84d4570a52b5, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d270031700ca, step: None, globals: &[], callees: FN_87_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3af064485a6d, step: None, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_892a13580cac, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0c9da71476d6, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_a33e0fe109a3, step: None, globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b1bc25a5822, step: None, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0d4d98c86388, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_2b44aaeb597d, step: None, globals: &[], callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_355_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_051d0f6d698c, step: None, globals: &[], callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_78390cdd8efa, step: None, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ec74ceeb9093, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_ec74ceeb9093_step), globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e0e0478da93c, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_f9883dba1401, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_368_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_c6c426aca615, step: None, globals: &[], callees: FN_92_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_74bd4d312fe0, step: None, globals: &[], callees: FN_263_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_305_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_380_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_371_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d065510bc248, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_d065510bc248_step), globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a2b8a12efcb9, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_67ca762420fc, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_67ca762420fc_step), globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_382_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_031f3de91df6, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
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
    sig_p_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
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
    (2229905u128, [0xf0, 0x1c, 0x2a, 0xb3, 0x5d, 0x7d, 0x38, 0xa0, 0x79, 0x9f, 0xfd, 0x07, 0x21, 0x70, 0x02, 0xab, 0x2f, 0x98, 0x08, 0xa9, 0x48, 0xf7, 0x29, 0x91, 0x28, 0x1d, 0x9f, 0xdd, 0x8e, 0x45, 0xfd, 0x90]),
    (2229905u128, [0xdf, 0xf0, 0xf8, 0x5c, 0x97, 0x06, 0x9b, 0x74, 0xc0, 0x67, 0x2f, 0x23, 0x1f, 0x73, 0x87, 0xff, 0x86, 0xc6, 0xb3, 0x4e, 0xe9, 0xb2, 0xb7, 0xdd, 0x4b, 0xa7, 0xe1, 0xf2, 0x0c, 0x4b, 0x8b, 0xe5]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_88792/f1681@l8589994064",
    accounting_version: 2u32,
    wasm_sha256: [0x94, 0xfc, 0x39, 0x0f, 0x9d, 0x75, 0xb9, 0x63, 0xad, 0x8f, 0x48, 0x83, 0xa0, 0x59, 0x7e, 0x6d, 0xb9, 0x33, 0xbd, 0x3f, 0xa2, 0x27, 0x38, 0x26, 0x20, 0x6a, 0x4b, 0x07, 0x61, 0xc7, 0xef, 0x92],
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

pub mod desc_5 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize];
const FN_0_CALLEES: &[usize] = &[92usize];
const FN_1_CALLEES: &[usize] = &[0usize, 92usize];
const FN_2_CALLEES: &[usize] = &[0usize, 92usize];
const FN_3_CALLEES: &[usize] = &[0usize, 92usize];
const FN_4_CALLEES: &[usize] = &[0usize, 92usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 92usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 10usize, 92usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 11usize, 92usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 92usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 12usize, 92usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 2usize, 92usize];
const FN_12_CALLEES: &[usize] = &[0usize, 110usize];
const FN_13_CALLEES: &[usize] = &[0usize, 110usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 92usize];
const FN_19_CALLEES: &[usize] = &[0usize, 92usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 92usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 110usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 92usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 92usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 92usize];
const FN_29_CALLEES: &[usize] = &[0usize, 92usize];
const FN_30_CALLEES: &[usize] = &[0usize, 92usize];
const FN_31_CALLEES: &[usize] = &[0usize, 92usize];
const FN_32_CALLEES: &[usize] = &[0usize, 92usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 111usize, 0usize, 92usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 111usize, 1usize, 92usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 92usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 92usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 111usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 111usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 112usize];
const FN_40_CALLEES: &[usize] = &[0usize, 112usize];
const FN_41_CALLEES: &[usize] = &[0usize, 112usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 111usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 111usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 110usize, 92usize, 2usize, 93usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 113usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 92usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 92usize];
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
const FN_57_CALLEES: &[usize] = &[0usize, 92usize];
const FN_58_CALLEES: &[usize] = &[0usize, 92usize];
const FN_59_CALLEES: &[usize] = &[0usize, 0usize];
const FN_60_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_61_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_62_CALLEES: &[usize] = &[0usize, 92usize];
const FN_63_CALLEES: &[usize] = &[0usize, 14usize];
const FN_64_CALLEES: &[usize] = &[0usize];
const FN_65_GLOBALS: &[usize] = &[15usize];
const FN_65_CALLEES: &[usize] = &[0usize, 18usize, 2usize, 10usize];
const FN_66_CALLEES: &[usize] = &[0usize];
const FN_67_GLOBALS: &[usize] = &[15usize];
const FN_67_CALLEES: &[usize] = &[0usize, 20usize, 2usize, 10usize];
const FN_68_CALLEES: &[usize] = &[0usize, 13usize, 9usize, 111usize, 112usize, 1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 11usize, 13usize, 114usize, 0usize, 111usize, 112usize, 13usize, 9usize, 20usize, 94usize, 115usize];
const FN_70_CALLEES: &[usize] = &[0usize, 1usize, 9usize, 0usize, 95usize];
const FN_71_CALLEES: &[usize] = &[0usize, 9usize, 11usize, 13usize, 0usize, 0usize, 95usize];
const FN_72_CALLEES: &[usize] = &[0usize, 2usize, 92usize, 22usize, 116usize, 1usize, 117usize, 118usize, 119usize, 0usize, 19usize, 17usize, 114usize, 112usize, 2usize, 12usize, 1usize];
const FN_73_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 22usize, 116usize, 92usize, 14usize, 120usize, 121usize, 118usize, 1usize, 0usize, 95usize];
const FN_74_CALLEES: &[usize] = &[0usize, 19usize, 14usize, 92usize];
const FN_75_CALLEES: &[usize] = &[0usize, 25usize, 14usize, 92usize];
const FN_76_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 14usize, 14usize, 22usize, 16usize, 19usize, 20usize, 95usize];
const FN_77_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 14usize, 14usize, 19usize, 95usize];
const FN_78_GLOBALS: &[usize] = &[8usize];
const FN_78_CALLEES: &[usize] = &[0usize, 110usize, 14usize, 15usize, 92usize, 13usize, 14usize, 14usize, 10usize, 112usize, 15usize, 20usize, 2usize, 23usize, 95usize];
const FN_79_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_80_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_81_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 14usize, 14usize, 2usize, 16usize, 22usize, 119usize, 112usize, 115usize, 2usize, 95usize];
const FN_82_CALLEES: &[usize] = &[0usize, 19usize];
const FN_83_CALLEES: &[usize] = &[0usize, 24usize, 19usize, 1usize];
const FN_84_CALLEES: &[usize] = &[0usize, 24usize, 28usize, 0usize];
const FN_85_CALLEES: &[usize] = &[0usize, 2usize, 92usize, 24usize, 19usize, 1usize];
const FN_86_CALLEES: &[usize] = &[0usize, 24usize, 19usize, 92usize, 9usize, 1usize, 95usize, 11usize, 13usize];
const FN_87_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 92usize, 24usize, 19usize, 13usize, 95usize, 14usize];
const FN_88_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 24usize, 19usize, 20usize, 21usize, 9usize, 95usize, 111usize, 94usize, 13usize];
const FN_89_GLOBALS: &[usize] = &[8usize];
const FN_89_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 92usize, 19usize, 0usize, 17usize];
const FN_90_CALLEES: &[usize] = &[0usize, 24usize, 19usize, 92usize, 1usize, 5usize, 29usize, 9usize, 95usize, 111usize, 94usize, 115usize, 119usize, 13usize];
const FN_91_CALLEES: &[usize] = &[0usize, 22usize, 116usize, 117usize, 118usize, 119usize];
const FN_92_CALLEES: &[usize] = &[0usize, 92usize, 0usize, 122usize, 9usize, 22usize, 17usize, 0usize, 95usize];
const FN_93_CALLEES: &[usize] = &[0usize, 92usize];
const FN_94_CALLEES: &[usize] = &[0usize, 92usize];
const FN_95_CALLEES: &[usize] = &[0usize, 0usize];
const FN_96_CALLEES: &[usize] = &[0usize];
const FN_97_CALLEES: &[usize] = &[0usize, 92usize];
const FN_98_CALLEES: &[usize] = &[0usize, 3usize];
const FN_99_CALLEES: &[usize] = &[0usize, 92usize];
const FN_100_CALLEES: &[usize] = &[0usize, 92usize];
const FN_101_CALLEES: &[usize] = &[0usize, 92usize];
const FN_102_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_102_CALLEES: &[usize] = &[0usize, 31usize, 92usize];
const FN_103_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_103_CALLEES: &[usize] = &[0usize, 33usize, 92usize, 32usize];
const FN_104_GLOBALS: &[usize] = &[1usize];
const FN_104_CALLEES: &[usize] = &[0usize, 92usize];
const FN_105_GLOBALS: &[usize] = &[1usize];
const FN_105_CALLEES: &[usize] = &[0usize, 39usize, 92usize, 15usize];
const FN_106_GLOBALS: &[usize] = &[1usize];
const FN_106_CALLEES: &[usize] = &[0usize, 92usize];
const FN_107_GLOBALS: &[usize] = &[1usize];
const FN_107_CALLEES: &[usize] = &[0usize, 10usize, 92usize];
const FN_108_GLOBALS: &[usize] = &[1usize];
const FN_108_CALLEES: &[usize] = &[0usize, 11usize, 92usize];
const FN_109_CALLEES: &[usize] = &[0usize, 123usize];
const FN_110_CALLEES: &[usize] = &[0usize, 123usize];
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
const FN_120_CALLEES: &[usize] = &[0usize, 123usize, 92usize, 44usize];
const FN_121_CALLEES: &[usize] = &[0usize, 46usize];
const FN_122_CALLEES: &[usize] = &[0usize, 47usize];
const FN_123_GLOBALS: &[usize] = &[16usize];
const FN_123_CALLEES: &[usize] = &[0usize, 123usize, 45usize, 11usize, 8usize, 33usize, 0usize, 3usize];
const FN_124_GLOBALS: &[usize] = &[16usize, 19usize, 18usize];
const FN_124_CALLEES: &[usize] = &[0usize, 123usize];
const FN_125_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_125_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 92usize];
const FN_126_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 50usize, 47usize, 92usize];
const FN_127_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_127_CALLEES: &[usize] = &[0usize, 51usize, 48usize, 92usize];
const FN_128_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize, 1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 123usize, 92usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_129_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize];
const FN_129_CALLEES: &[usize] = &[0usize, 123usize, 92usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_130_CALLEES: &[usize] = &[0usize, 57usize, 33usize, 92usize, 46usize, 47usize];
const FN_131_CALLEES: &[usize] = &[0usize, 92usize];
const FN_132_CALLEES: &[usize] = &[0usize, 92usize];
const FN_133_CALLEES: &[usize] = &[0usize, 92usize];
const FN_134_CALLEES: &[usize] = &[0usize, 92usize];
const FN_135_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_135_CALLEES: &[usize] = &[0usize, 92usize, 32usize, 19usize, 31usize];
const FN_136_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_136_CALLEES: &[usize] = &[0usize, 92usize, 0usize, 111usize, 1usize, 2usize];
const FN_137_CALLEES: &[usize] = &[0usize, 32usize, 9usize];
const FN_138_CALLEES: &[usize] = &[0usize, 32usize, 10usize];
const FN_139_CALLEES: &[usize] = &[0usize, 32usize, 11usize];
const FN_140_GLOBALS: &[usize] = &[19usize];
const FN_140_CALLEES: &[usize] = &[0usize, 123usize];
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
const FN_151_CALLEES: &[usize] = &[0usize, 2usize, 25usize, 1usize];
const FN_152_GLOBALS: &[usize] = &[21usize];
const FN_152_CALLEES: &[usize] = &[0usize, 53usize, 92usize];
const FN_153_CALLEES: &[usize] = &[0usize];
const FN_154_GLOBALS: &[usize] = &[21usize];
const FN_154_CALLEES: &[usize] = &[0usize, 10usize, 0usize, 92usize];
const FN_155_GLOBALS: &[usize] = &[21usize];
const FN_155_CALLEES: &[usize] = &[0usize, 92usize];
const FN_156_CALLEES: &[usize] = &[0usize, 55usize];
const FN_157_CALLEES: &[usize] = &[0usize, 10usize, 0usize, 92usize, 73usize];
const FN_158_CALLEES: &[usize] = &[0usize, 45usize, 57usize, 33usize, 73usize];
const FN_159_CALLEES: &[usize] = &[0usize, 5usize, 73usize, 1usize];
const FN_160_CALLEES: &[usize] = &[0usize, 6usize];
const FN_161_GLOBALS: &[usize] = &[8usize];
const FN_161_CALLEES: &[usize] = &[0usize, 92usize, 25usize, 1usize, 0usize];
const FN_162_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_162_CALLEES: &[usize] = &[0usize, 92usize, 60usize];
const FN_163_GLOBALS: &[usize] = &[16usize, 1usize, 19usize];
const FN_163_CALLEES: &[usize] = &[0usize, 60usize, 92usize, 0usize, 110usize, 37usize, 46usize];
const FN_164_GLOBALS: &[usize] = &[1usize];
const FN_164_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 2usize];
const FN_165_GLOBALS: &[usize] = &[1usize];
const FN_165_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 3usize];
const FN_166_GLOBALS: &[usize] = &[1usize];
const FN_166_CALLEES: &[usize] = &[0usize, 61usize, 92usize, 4usize];
const FN_167_GLOBALS: &[usize] = &[1usize];
const FN_167_CALLEES: &[usize] = &[0usize, 62usize, 92usize, 39usize];
const FN_168_GLOBALS: &[usize] = &[1usize];
const FN_168_CALLEES: &[usize] = &[0usize, 62usize, 92usize, 40usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 23usize, 1usize, 10usize, 1usize, 0usize, 15usize, 95usize, 73usize];
const FN_170_CALLEES: &[usize] = &[0usize, 2usize, 25usize];
const FN_171_CALLEES: &[usize] = &[0usize, 75usize, 96usize];
const FN_172_CALLEES: &[usize] = &[0usize, 124usize];
const FN_173_CALLEES: &[usize] = &[0usize, 124usize];
const FN_174_CALLEES: &[usize] = &[0usize, 76usize];
const FN_175_CALLEES: &[usize] = &[0usize, 76usize];
const FN_176_CALLEES: &[usize] = &[0usize, 76usize];
const FN_177_CALLEES: &[usize] = &[0usize, 76usize];
const FN_178_GLOBALS: &[usize] = &[21usize];
const FN_178_CALLEES: &[usize] = &[0usize, 54usize, 92usize];
const FN_179_CALLEES: &[usize] = &[0usize, 92usize];
const FN_180_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 25usize, 10usize, 15usize, 0usize, 95usize];
const FN_181_CALLEES: &[usize] = &[0usize, 14usize, 25usize, 1usize, 2usize, 10usize, 15usize, 95usize, 53usize];
const FN_182_CALLEES: &[usize] = &[0usize, 92usize, 1usize, 26usize, 25usize, 23usize, 0usize, 10usize, 1usize, 0usize, 95usize, 53usize];
const FN_183_GLOBALS: &[usize] = &[21usize];
const FN_183_CALLEES: &[usize] = &[0usize, 83usize, 73usize, 75usize, 84usize];
const FN_184_CALLEES: &[usize] = &[0usize, 68usize, 86usize];
const FN_185_CALLEES: &[usize] = &[0usize, 85usize, 73usize];
const FN_186_CALLEES: &[usize] = &[0usize, 23usize, 2usize, 25usize];
const FN_187_CALLEES: &[usize] = &[0usize, 75usize, 92usize, 25usize, 26usize, 2usize, 1usize, 10usize, 1usize, 95usize, 53usize, 1usize, 111usize, 0usize, 0usize, 126usize, 23usize, 127usize, 89usize];
const FN_188_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_188_CALLEES: &[usize] = &[0usize, 54usize, 92usize, 90usize, 73usize];
const FN_189_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_189_CALLEES: &[usize] = &[0usize, 54usize, 92usize, 90usize, 73usize];
const FN_190_CALLEES: &[usize] = &[0usize, 92usize, 69usize, 86usize, 92usize];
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
const FN_204_CALLEES: &[usize] = &[0usize, 0usize, 92usize];
const FN_205_CALLEES: &[usize] = &[0usize, 1usize, 92usize];
const FN_206_CALLEES: &[usize] = &[0usize, 92usize];
const FN_207_CALLEES: &[usize] = &[0usize, 92usize];
const FN_208_CALLEES: &[usize] = &[0usize, 92usize];
const FN_209_CALLEES: &[usize] = &[0usize, 0usize, 92usize, 1usize, 0usize];
const FN_210_CALLEES: &[usize] = &[0usize, 92usize, 1usize];
const FN_211_CALLEES: &[usize] = &[0usize, 14usize, 14usize];
const FN_212_CALLEES: &[usize] = &[0usize, 15usize, 14usize];
const FN_213_CALLEES: &[usize] = &[0usize, 1usize];
const FN_214_CALLEES: &[usize] = &[0usize, 25usize, 16usize];
const FN_215_CALLEES: &[usize] = &[0usize, 38usize, 16usize];
const FN_216_CALLEES: &[usize] = &[0usize, 26usize, 16usize];
const FN_217_CALLEES: &[usize] = &[0usize, 4usize, 6usize];
const FN_218_CALLEES: &[usize] = &[0usize, 2usize, 16usize];
const FN_219_CALLEES: &[usize] = &[0usize, 1usize, 16usize];
const FN_220_CALLEES: &[usize] = &[0usize, 92usize, 9usize, 11usize, 128usize, 13usize, 2usize, 27usize, 95usize];
const FN_221_CALLEES: &[usize] = &[0usize, 5usize, 1usize, 0usize, 92usize, 8usize, 129usize];
const FN_222_CALLEES: &[usize] = &[0usize, 9usize, 13usize, 24usize, 11usize, 0usize, 1usize, 95usize];
const FN_223_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 14usize, 24usize, 39usize, 16usize, 1usize];
const FN_224_CALLEES: &[usize] = &[0usize, 1usize, 24usize, 19usize, 1usize];
const FN_225_CALLEES: &[usize] = &[0usize, 1usize, 24usize, 19usize, 1usize, 92usize];
const FN_226_CALLEES: &[usize] = &[0usize, 1usize, 24usize, 19usize, 0usize, 92usize, 1usize, 2usize];
const FN_227_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 92usize];
const FN_228_CALLEES: &[usize] = &[0usize, 1usize, 24usize, 19usize, 9usize, 0usize, 92usize, 2usize];
const FN_229_CALLEES: &[usize] = &[0usize, 1usize, 5usize, 29usize, 92usize];
const FN_230_CALLEES: &[usize] = &[0usize, 0usize, 24usize, 21usize, 1usize, 1usize, 19usize, 13usize, 4usize, 14usize, 95usize, 92usize];
const FN_231_CALLEES: &[usize] = &[0usize, 1usize, 24usize, 20usize, 19usize];
const FN_232_CALLEES: &[usize] = &[0usize, 1usize, 24usize, 19usize, 1usize, 2usize, 14usize];
const FN_233_CALLEES: &[usize] = &[0usize, 1usize, 24usize, 1usize, 20usize, 21usize, 72usize, 92usize, 19usize, 0usize, 1usize, 11usize, 2usize, 13usize, 14usize, 95usize, 10usize];
const FN_234_CALLEES: &[usize] = &[0usize, 92usize, 130usize];
const FN_235_CALLEES: &[usize] = &[0usize];
const FN_236_CALLEES: &[usize] = &[0usize];
const FN_237_CALLEES: &[usize] = &[0usize];
const FN_238_CALLEES: &[usize] = &[0usize, 1usize, 24usize, 19usize, 1usize, 92usize, 1usize, 5usize, 0usize, 1usize, 0usize, 6usize, 4usize, 9usize, 76usize, 14usize, 13usize, 14usize, 95usize, 11usize, 13usize, 2usize, 0usize, 10usize, 10usize, 8usize, 16usize, 2usize, 77usize, 78usize, 79usize, 72usize];
const FN_239_CALLEES: &[usize] = &[0usize, 0usize, 7usize, 8usize, 14usize, 9usize, 13usize, 1usize, 24usize, 19usize, 1usize, 92usize, 14usize, 15usize, 95usize, 2usize];
const FN_240_CALLEES: &[usize] = &[0usize, 1usize, 24usize, 19usize, 1usize, 5usize, 6usize, 14usize, 11usize, 13usize, 2usize, 0usize, 10usize, 9usize, 8usize, 4usize];
const FN_241_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 24usize, 19usize, 1usize, 2usize];
const FN_242_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 24usize, 19usize, 1usize, 12usize, 75usize, 0usize, 13usize, 10usize, 9usize, 14usize, 95usize];
const FN_243_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 13usize, 1usize, 24usize, 19usize, 1usize, 7usize, 8usize, 9usize, 14usize, 92usize, 14usize, 95usize, 3usize, 2usize, 21usize];
const FN_244_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 13usize, 1usize, 24usize, 19usize, 1usize, 7usize, 8usize, 14usize, 9usize, 92usize, 14usize, 95usize, 72usize, 15usize, 16usize];
const FN_245_CALLEES: &[usize] = &[0usize, 131usize];
const FN_246_CALLEES: &[usize] = &[0usize, 104usize, 28usize, 131usize, 1usize, 92usize, 14usize];
const FN_247_CALLEES: &[usize] = &[0usize, 7usize, 0usize, 4usize];
const FN_248_CALLEES: &[usize] = &[0usize, 104usize, 28usize, 131usize, 1usize, 92usize, 14usize];
const FN_249_CALLEES: &[usize] = &[0usize, 28usize, 117usize, 1usize, 92usize, 8usize, 129usize, 14usize];
const FN_250_CALLEES: &[usize] = &[0usize, 117usize, 92usize];
const FN_251_CALLEES: &[usize] = &[0usize, 117usize, 24usize, 92usize];
const FN_252_CALLEES: &[usize] = &[0usize, 3usize, 6usize, 24usize, 0usize, 4usize, 2usize, 0usize];
const FN_253_CALLEES: &[usize] = &[0usize, 117usize, 2usize, 1usize, 0usize, 24usize, 1usize, 118usize, 120usize, 121usize, 132usize, 0usize];
const FN_254_CALLEES: &[usize] = &[0usize, 117usize, 3usize, 0usize, 1usize, 0usize, 2usize, 24usize, 0usize, 0usize, 1usize, 0usize];
const FN_255_CALLEES: &[usize] = &[0usize, 24usize, 131usize, 10usize, 92usize, 1usize, 130usize, 121usize, 133usize, 128usize];
const FN_256_CALLEES: &[usize] = &[0usize, 121usize, 73usize, 120usize, 13usize, 117usize, 14usize, 95usize, 92usize, 0usize];
const FN_257_CALLEES: &[usize] = &[0usize, 117usize, 73usize, 24usize, 118usize, 1usize];
const FN_258_CALLEES: &[usize] = &[0usize, 24usize, 4usize, 1usize];
const FN_259_CALLEES: &[usize] = &[0usize, 117usize, 120usize, 121usize, 132usize, 1usize, 1usize];
const FN_260_CALLEES: &[usize] = &[0usize];
const FN_261_CALLEES: &[usize] = &[0usize, 20usize, 92usize, 134usize, 0usize, 11usize, 16usize, 117usize, 24usize, 9usize, 95usize];
const FN_262_CALLEES: &[usize] = &[0usize, 1usize, 92usize, 0usize, 1usize];
const FN_263_CALLEES: &[usize] = &[0usize, 17usize, 13usize, 24usize, 10usize, 130usize, 1usize, 18usize, 14usize, 92usize, 73usize, 95usize, 131usize, 1usize, 117usize, 0usize, 28usize, 6usize, 135usize, 5usize, 8usize, 129usize, 90usize, 29usize, 30usize, 2usize, 16usize];
const FN_264_CALLEES: &[usize] = &[0usize, 120usize, 121usize];
const FN_265_CALLEES: &[usize] = &[0usize, 120usize, 121usize];
const FN_266_CALLEES: &[usize] = &[0usize, 117usize];
const FN_267_CALLEES: &[usize] = &[0usize, 136usize, 117usize, 24usize, 82usize, 120usize, 121usize];
const FN_268_CALLEES: &[usize] = &[0usize, 117usize, 136usize];
const FN_269_CALLEES: &[usize] = &[0usize, 117usize, 136usize];
const FN_270_CALLEES: &[usize] = &[0usize, 131usize, 2usize, 24usize, 130usize, 117usize];
const FN_271_CALLEES: &[usize] = &[0usize, 24usize, 106usize, 1usize];
const FN_272_CALLEES: &[usize] = &[0usize, 24usize, 131usize, 108usize, 10usize, 92usize, 1usize, 2usize, 130usize, 73usize, 112usize, 117usize];
const FN_273_CALLEES: &[usize] = &[0usize, 73usize];
const FN_274_CALLEES: &[usize] = &[0usize, 117usize, 73usize, 84usize, 103usize, 24usize, 1usize, 13usize, 14usize, 95usize, 92usize, 2usize, 120usize, 121usize, 1usize, 137usize, 107usize, 83usize, 81usize, 105usize, 0usize, 118usize, 130usize];
const FN_275_CALLEES: &[usize] = &[0usize, 117usize];
const FN_276_CALLEES: &[usize] = &[0usize, 117usize];
const FN_277_CALLEES: &[usize] = &[0usize, 117usize, 0usize, 0usize, 16usize];
const FN_278_CALLEES: &[usize] = &[0usize, 85usize, 0usize, 0usize, 16usize];
const FN_279_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 6usize, 0usize];
const FN_280_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 85usize, 0usize];
const FN_281_CALLEES: &[usize] = &[0usize, 1usize, 6usize];
const FN_282_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_283_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_284_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_285_CALLEES: &[usize] = &[0usize, 121usize, 117usize, 120usize];
const FN_286_CALLEES: &[usize] = &[0usize, 74usize, 1usize, 0usize, 3usize, 2usize, 0usize, 29usize, 0usize, 3usize, 0usize, 16usize];
const FN_287_CALLEES: &[usize] = &[0usize, 3usize, 117usize, 105usize, 0usize, 121usize, 1usize, 85usize, 2usize, 0usize, 74usize, 6usize, 83usize, 12usize, 0usize, 0usize, 0usize, 16usize, 0usize, 3usize, 1usize];
const FN_288_CALLEES: &[usize] = &[0usize, 3usize, 117usize, 0usize, 1usize, 121usize, 0usize, 74usize, 85usize, 2usize, 6usize, 12usize, 10usize, 1usize, 0usize, 3usize, 0usize];
const FN_289_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 117usize, 74usize, 0usize, 6usize, 121usize, 0usize, 111usize, 1usize, 0usize, 0usize, 0usize, 85usize, 2usize, 83usize, 12usize, 0usize, 1usize, 0usize, 0usize, 0usize, 16usize, 3usize, 10usize, 11usize, 86usize, 24usize, 1usize];
const FN_290_CALLEES: &[usize] = &[0usize, 3usize, 117usize, 0usize, 74usize, 1usize, 0usize, 6usize, 0usize, 2usize, 12usize, 0usize, 3usize, 1usize, 24usize, 0usize];
const FN_291_CALLEES: &[usize] = &[0usize, 24usize, 130usize, 1usize];
const FN_292_CALLEES: &[usize] = &[0usize, 24usize, 130usize, 1usize];
const FN_293_CALLEES: &[usize] = &[0usize, 1usize, 136usize, 1usize, 1usize, 0usize, 6usize, 12usize, 0usize, 92usize, 137usize, 0usize];
const FN_294_CALLEES: &[usize] = &[0usize, 117usize, 3usize, 0usize, 27usize, 16usize, 1usize, 0usize, 0usize, 24usize, 1usize, 0usize, 0usize, 1usize, 7usize, 6usize, 92usize, 5usize, 2usize, 13usize, 3usize, 14usize, 95usize, 1usize, 0usize, 4usize, 130usize, 0usize, 137usize, 1usize, 0usize, 0usize, 0usize, 0usize, 118usize, 16usize, 1usize, 87usize, 0usize, 6usize, 1usize, 74usize, 12usize, 2usize, 106usize, 10usize, 1usize, 109usize, 3usize, 5usize, 0usize, 1usize, 2usize];
const FN_295_CALLEES: &[usize] = &[0usize, 1usize, 117usize, 1usize, 3usize, 5usize, 0usize, 6usize, 13usize, 92usize, 14usize, 73usize, 0usize, 95usize];
const FN_296_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 1usize, 3usize, 5usize, 6usize, 0usize, 2usize, 73usize, 92usize, 1usize, 0usize, 14usize, 95usize, 24usize, 2usize, 1usize, 8usize, 130usize, 7usize, 16usize];
const FN_297_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 24usize, 19usize, 18usize, 14usize, 19usize, 95usize];
const FN_298_CALLEES: &[usize] = &[0usize, 88usize, 80usize, 13usize, 24usize, 1usize, 2usize, 16usize, 1usize, 95usize];
const FN_299_CALLEES: &[usize] = &[0usize, 117usize, 24usize, 92usize, 73usize];
const FN_300_CALLEES: &[usize] = &[0usize, 24usize, 130usize, 1usize];
const FN_301_CALLEES: &[usize] = &[0usize, 117usize, 1usize, 12usize, 0usize, 0usize];
const FN_302_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 24usize, 19usize, 1usize, 9usize, 4usize, 6usize, 5usize, 2usize, 10usize, 0usize, 92usize, 0usize, 14usize, 1usize, 95usize];
const FN_303_CALLEES: &[usize] = &[0usize, 117usize, 24usize, 92usize, 130usize, 73usize, 13usize, 14usize, 95usize];
const FN_304_CALLEES: &[usize] = &[0usize, 92usize, 2usize, 1usize, 22usize, 120usize, 121usize, 128usize, 118usize];
const FN_305_CALLEES: &[usize] = &[0usize, 71usize];
const FN_306_CALLEES: &[usize] = &[92usize];
const FN_324_CALLEES: &[usize] = &[92usize];
const FN_334_CALLEES: &[usize] = &[92usize];
const FN_335_CALLEES: &[usize] = &[92usize];
const FN_338_CALLEES: &[usize] = &[92usize];
const FN_339_CALLEES: &[usize] = &[92usize];
const FN_341_CALLEES: &[usize] = &[92usize];
const FN_343_CALLEES: &[usize] = &[92usize];
const FN_345_CALLEES: &[usize] = &[92usize];
const FN_350_CALLEES: &[usize] = &[92usize];
const FN_353_CALLEES: &[usize] = &[125usize];
const FN_355_CALLEES: &[usize] = &[92usize];
const FN_362_CALLEES: &[usize] = &[92usize];
const FN_368_CALLEES: &[usize] = &[92usize];
const FN_369_CALLEES: &[usize] = &[92usize];
const FN_370_CALLEES: &[usize] = &[92usize];
const FN_371_CALLEES: &[usize] = &[92usize];
const FN_372_CALLEES: &[usize] = &[92usize];
const FN_373_CALLEES: &[usize] = &[136usize];
const FN_374_CALLEES: &[usize] = &[117usize, 135usize];
const FN_378_CALLEES: &[usize] = &[92usize];
const FN_380_CALLEES: &[usize] = &[92usize];
const FN_381_CALLEES: &[usize] = &[92usize];
const FN_382_CALLEES: &[usize] = &[0usize, 92usize, 91usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_96cdc31491a4, step: None, globals: &[], callees: FN_290_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0360b08fd203, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4_step), globals: &[], callees: FN_293_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_c511a81c728b, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_c511a81c728b_step), globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_99e64eee5d68, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_386fc76c927a, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_386fc76c927a_step), globals: &[], callees: FN_295_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e3c76975f3b3, step: None, globals: &[], callees: FN_208_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fb11afb39efe, step: None, globals: &[], callees: FN_294_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_aa8df30830fe, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ec29e509ed1f, step: None, globals: &[], callees: FN_254_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d_step), globals: &[], callees: FN_252_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_d65cb2730dbe, step: None, globals: &[], callees: FN_286_CALLEES },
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
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_442f595c3b57, step: None, globals: &[], callees: FN_246_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0333c7af5136, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86_step), globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_cbbff01c35f8, step: None, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_dfe71ad71480, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_dfe71ad71480_step), globals: &[], callees: FN_274_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_07b48fdaec56, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_4f6b6ae79126, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_4f6b6ae79126_step), globals: &[], callees: FN_296_CALLEES },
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
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d_step), globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e_step), globals: &[], callees: FN_280_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_32a0d4d3ef30, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2695be77262d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa4006f5049a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_832b4bcc69ce, step: None, globals: &[], callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_373_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_a07e8e24d23d, step: None, globals: &[], callees: FN_374_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_378_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_372_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6a416ba3c780, step: None, globals: &[], callees: FN_224_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_32f4754fd584, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_381_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3af064485a6d, step: None, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_892a13580cac, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0c9da71476d6, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_a33e0fe109a3, step: None, globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b1bc25a5822, step: None, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0d4d98c86388, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_2b44aaeb597d, step: None, globals: &[], callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_355_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_051d0f6d698c, step: None, globals: &[], callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_78390cdd8efa, step: None, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ec74ceeb9093, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_ec74ceeb9093_step), globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e0e0478da93c, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_f9883dba1401, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_368_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_c6c426aca615, step: None, globals: &[], callees: FN_92_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_74bd4d312fe0, step: None, globals: &[], callees: FN_263_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_305_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_380_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_371_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d065510bc248, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_d065510bc248_step), globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a2b8a12efcb9, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_67ca762420fc, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_67ca762420fc_step), globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_382_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_031f3de91df6, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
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
    sig_p_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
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
    (2229905u128, [0xe9, 0x5e, 0xac, 0x9f, 0x69, 0xdc, 0xea, 0xeb, 0x28, 0x02, 0x9b, 0xab, 0xaa, 0x12, 0x36, 0x03, 0xf6, 0x2d, 0x5c, 0xc9, 0x71, 0x55, 0x81, 0x3e, 0xaf, 0xe2, 0x2f, 0x44, 0x3f, 0xaa, 0x47, 0xbf]),
    (2229905u128, [0x7c, 0xb7, 0xe6, 0xd6, 0x3f, 0x2a, 0xc2, 0xdd, 0xb0, 0xe1, 0xfa, 0x5c, 0x38, 0x5b, 0x2c, 0x1f, 0x52, 0x1c, 0x46, 0x11, 0x1e, 0x50, 0x29, 0xe3, 0x13, 0x0e, 0xd6, 0x5f, 0x92, 0x70, 0x9a, 0x0a]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_88792/f1681@l8589998096",
    accounting_version: 2u32,
    wasm_sha256: [0x1b, 0x4a, 0x17, 0xf9, 0x35, 0x91, 0x63, 0xfc, 0x35, 0x09, 0x47, 0x69, 0xbd, 0xfe, 0x33, 0x2c, 0xf7, 0x58, 0x06, 0x92, 0x67, 0x6b, 0x7c, 0x18, 0x86, 0x87, 0x08, 0x99, 0x10, 0x5f, 0xe9, 0x6f],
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

