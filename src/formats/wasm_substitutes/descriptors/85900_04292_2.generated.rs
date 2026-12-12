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

//! Generated native Rust WebAssembly substitute descriptors `85900_04292_2`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteModuleMeta, SubstituteVm, WasmLinearMemory,
    WasmSubstituteDescriptor, WasmSubstituteHost, WasmSubstituteInstance,
    WasmTable, WasmTrap, ops,
};

pub mod desc_0 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize, 32usize, 33usize, 34usize, 35usize, 36usize];
const FN_0_CALLEES: &[usize] = &[156usize];
const FN_1_CALLEES: &[usize] = &[0usize, 156usize];
const FN_2_CALLEES: &[usize] = &[0usize, 156usize];
const FN_3_CALLEES: &[usize] = &[0usize, 156usize];
const FN_4_CALLEES: &[usize] = &[0usize, 156usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 156usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 8usize, 156usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 9usize, 156usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 156usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 10usize, 156usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 156usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 5usize, 156usize];
const FN_12_CALLEES: &[usize] = &[0usize, 142usize];
const FN_13_CALLEES: &[usize] = &[0usize, 142usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 156usize];
const FN_19_CALLEES: &[usize] = &[0usize, 156usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 156usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 156usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 142usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 156usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 156usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 156usize];
const FN_29_CALLEES: &[usize] = &[0usize, 156usize];
const FN_30_CALLEES: &[usize] = &[0usize, 156usize];
const FN_31_CALLEES: &[usize] = &[0usize, 156usize];
const FN_32_CALLEES: &[usize] = &[0usize, 156usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 143usize, 0usize, 156usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 143usize, 1usize, 156usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 156usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 156usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 143usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 143usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 144usize];
const FN_40_CALLEES: &[usize] = &[0usize, 144usize];
const FN_41_CALLEES: &[usize] = &[0usize, 144usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 143usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 156usize, 143usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 142usize, 156usize, 2usize, 157usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 145usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 156usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 156usize];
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
const FN_57_CALLEES: &[usize] = &[0usize, 156usize];
const FN_58_CALLEES: &[usize] = &[0usize, 156usize];
const FN_59_CALLEES: &[usize] = &[0usize, 0usize];
const FN_60_CALLEES: &[usize] = &[0usize];
const FN_61_CALLEES: &[usize] = &[0usize, 156usize];
const FN_62_CALLEES: &[usize] = &[0usize, 2usize];
const FN_63_CALLEES: &[usize] = &[0usize, 156usize];
const FN_64_CALLEES: &[usize] = &[0usize, 156usize];
const FN_65_CALLEES: &[usize] = &[0usize, 156usize];
const FN_66_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_66_CALLEES: &[usize] = &[0usize, 12usize, 156usize];
const FN_67_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_67_CALLEES: &[usize] = &[0usize, 14usize, 156usize, 13usize];
const FN_68_GLOBALS: &[usize] = &[1usize];
const FN_68_CALLEES: &[usize] = &[0usize, 156usize];
const FN_69_GLOBALS: &[usize] = &[1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 20usize, 156usize, 11usize];
const FN_70_GLOBALS: &[usize] = &[1usize];
const FN_70_CALLEES: &[usize] = &[0usize, 156usize];
const FN_71_GLOBALS: &[usize] = &[1usize];
const FN_71_CALLEES: &[usize] = &[0usize, 8usize, 156usize];
const FN_72_GLOBALS: &[usize] = &[1usize];
const FN_72_CALLEES: &[usize] = &[0usize, 9usize, 156usize];
const FN_73_CALLEES: &[usize] = &[0usize, 146usize];
const FN_74_CALLEES: &[usize] = &[0usize, 146usize];
const FN_75_CALLEES: &[usize] = &[0usize];
const FN_76_CALLEES: &[usize] = &[0usize, 40usize];
const FN_77_CALLEES: &[usize] = &[0usize, 40usize];
const FN_78_CALLEES: &[usize] = &[0usize, 40usize];
const FN_79_CALLEES: &[usize] = &[0usize, 13usize, 6usize, 12usize];
const FN_80_CALLEES: &[usize] = &[0usize, 13usize, 7usize, 12usize];
const FN_81_CALLEES: &[usize] = &[0usize, 13usize, 8usize, 12usize];
const FN_82_GLOBALS: &[usize] = &[15usize];
const FN_82_CALLEES: &[usize] = &[0usize, 45usize];
const FN_83_GLOBALS: &[usize] = &[8usize];
const FN_83_CALLEES: &[usize] = &[0usize, 14usize, 13usize, 7usize];
const FN_84_GLOBALS: &[usize] = &[18usize, 15usize, 1usize];
const FN_84_CALLEES: &[usize] = &[0usize, 146usize, 156usize, 25usize];
const FN_85_CALLEES: &[usize] = &[0usize, 44usize];
const FN_86_CALLEES: &[usize] = &[0usize, 45usize];
const FN_87_GLOBALS: &[usize] = &[15usize];
const FN_87_CALLEES: &[usize] = &[0usize, 146usize, 26usize, 11usize, 8usize, 14usize, 0usize, 3usize];
const FN_88_GLOBALS: &[usize] = &[15usize, 18usize, 17usize];
const FN_88_CALLEES: &[usize] = &[0usize, 146usize];
const FN_89_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_89_CALLEES: &[usize] = &[0usize, 47usize, 44usize, 156usize];
const FN_90_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_90_CALLEES: &[usize] = &[0usize, 48usize, 45usize, 156usize];
const FN_91_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_91_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 156usize];
const FN_92_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize, 1usize];
const FN_92_CALLEES: &[usize] = &[0usize, 146usize, 156usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_93_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize];
const FN_93_CALLEES: &[usize] = &[0usize, 146usize, 156usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_94_CALLEES: &[usize] = &[0usize, 55usize, 14usize, 156usize, 44usize, 45usize];
const FN_95_CALLEES: &[usize] = &[0usize, 156usize];
const FN_96_CALLEES: &[usize] = &[0usize, 156usize];
const FN_97_CALLEES: &[usize] = &[0usize, 156usize];
const FN_98_CALLEES: &[usize] = &[0usize, 156usize];
const FN_99_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_99_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 19usize, 12usize];
const FN_100_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_100_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 143usize, 1usize, 2usize];
const FN_101_CALLEES: &[usize] = &[0usize, 13usize, 9usize];
const FN_102_CALLEES: &[usize] = &[0usize, 13usize, 10usize];
const FN_103_CALLEES: &[usize] = &[0usize, 13usize, 11usize];
const FN_104_GLOBALS: &[usize] = &[18usize];
const FN_104_CALLEES: &[usize] = &[0usize, 146usize];
const FN_105_CALLEES: &[usize] = &[0usize, 27usize];
const FN_106_CALLEES: &[usize] = &[0usize, 51usize];
const FN_107_CALLEES: &[usize] = &[0usize, 52usize];
const FN_108_CALLEES: &[usize] = &[0usize, 53usize];
const FN_109_CALLEES: &[usize] = &[0usize, 54usize];
const FN_110_CALLEES: &[usize] = &[0usize, 50usize, 55usize];
const FN_111_CALLEES: &[usize] = &[0usize, 55usize];
const FN_112_CALLEES: &[usize] = &[0usize, 56usize];
const FN_113_CALLEES: &[usize] = &[0usize, 60usize];
const FN_114_CALLEES: &[usize] = &[0usize, 61usize];
const FN_115_CALLEES: &[usize] = &[0usize, 2usize, 16usize, 5usize];
const FN_116_GLOBALS: &[usize] = &[20usize];
const FN_116_CALLEES: &[usize] = &[0usize, 34usize, 156usize];
const FN_117_CALLEES: &[usize] = &[0usize];
const FN_118_GLOBALS: &[usize] = &[20usize];
const FN_118_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 156usize];
const FN_119_GLOBALS: &[usize] = &[20usize];
const FN_119_CALLEES: &[usize] = &[0usize, 156usize];
const FN_120_CALLEES: &[usize] = &[0usize, 36usize];
const FN_121_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 156usize, 71usize];
const FN_122_CALLEES: &[usize] = &[0usize, 26usize, 38usize, 14usize, 71usize];
const FN_123_CALLEES: &[usize] = &[0usize, 4usize, 71usize, 1usize];
const FN_124_CALLEES: &[usize] = &[0usize, 5usize];
const FN_125_GLOBALS: &[usize] = &[8usize];
const FN_125_CALLEES: &[usize] = &[0usize, 156usize, 16usize, 1usize, 0usize];
const FN_126_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 156usize, 41usize];
const FN_127_GLOBALS: &[usize] = &[15usize, 1usize, 18usize];
const FN_127_CALLEES: &[usize] = &[0usize, 41usize, 156usize, 0usize, 142usize, 18usize, 27usize];
const FN_128_GLOBALS: &[usize] = &[1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 42usize, 156usize, 2usize];
const FN_129_GLOBALS: &[usize] = &[1usize];
const FN_129_CALLEES: &[usize] = &[0usize, 42usize, 156usize, 3usize];
const FN_130_GLOBALS: &[usize] = &[1usize];
const FN_130_CALLEES: &[usize] = &[0usize, 42usize, 156usize, 4usize];
const FN_131_GLOBALS: &[usize] = &[1usize];
const FN_131_CALLEES: &[usize] = &[0usize, 43usize, 156usize, 20usize];
const FN_132_GLOBALS: &[usize] = &[1usize];
const FN_132_CALLEES: &[usize] = &[0usize, 43usize, 156usize, 21usize];
const FN_133_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 17usize, 1usize, 8usize, 0usize, 0usize, 1usize, 158usize, 71usize];
const FN_134_CALLEES: &[usize] = &[0usize, 2usize, 16usize];
const FN_135_CALLEES: &[usize] = &[0usize, 73usize, 159usize];
const FN_136_CALLEES: &[usize] = &[0usize, 147usize];
const FN_137_CALLEES: &[usize] = &[0usize, 147usize];
const FN_138_CALLEES: &[usize] = &[0usize, 74usize];
const FN_139_CALLEES: &[usize] = &[0usize, 74usize];
const FN_140_CALLEES: &[usize] = &[0usize, 74usize];
const FN_141_CALLEES: &[usize] = &[0usize, 74usize];
const FN_142_GLOBALS: &[usize] = &[20usize];
const FN_142_CALLEES: &[usize] = &[0usize, 35usize, 156usize];
const FN_143_CALLEES: &[usize] = &[0usize, 156usize];
const FN_144_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 16usize, 8usize, 1usize, 0usize, 158usize];
const FN_145_CALLEES: &[usize] = &[0usize, 12usize, 16usize, 1usize, 2usize, 8usize, 1usize, 158usize, 34usize];
const FN_146_CALLEES: &[usize] = &[0usize, 156usize, 1usize, 18usize, 16usize, 17usize, 0usize, 8usize, 0usize, 0usize, 158usize, 34usize];
const FN_147_GLOBALS: &[usize] = &[20usize];
const FN_147_CALLEES: &[usize] = &[0usize, 81usize, 71usize, 73usize, 82usize];
const FN_148_CALLEES: &[usize] = &[0usize, 49usize, 84usize];
const FN_149_CALLEES: &[usize] = &[0usize, 83usize, 71usize];
const FN_150_CALLEES: &[usize] = &[0usize, 17usize, 2usize, 16usize];
const FN_151_CALLEES: &[usize] = &[0usize, 73usize, 156usize, 16usize, 18usize, 2usize, 1usize, 8usize, 0usize, 158usize, 34usize, 1usize, 143usize, 0usize, 0usize, 149usize, 17usize, 150usize, 87usize];
const FN_152_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_152_CALLEES: &[usize] = &[0usize, 35usize, 156usize, 88usize, 71usize];
const FN_153_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_153_CALLEES: &[usize] = &[0usize, 35usize, 156usize, 88usize, 71usize];
const FN_154_CALLEES: &[usize] = &[0usize, 90usize, 50usize, 84usize, 156usize];
const FN_155_CALLEES: &[usize] = &[0usize, 88usize, 71usize];
const FN_156_CALLEES: &[usize] = &[0usize];
const FN_157_CALLEES: &[usize] = &[0usize];
const FN_158_CALLEES: &[usize] = &[0usize];
const FN_159_CALLEES: &[usize] = &[0usize];
const FN_160_CALLEES: &[usize] = &[0usize, 35usize];
const FN_161_CALLEES: &[usize] = &[0usize, 89usize];
const FN_162_CALLEES: &[usize] = &[0usize, 90usize];
const FN_163_CALLEES: &[usize] = &[0usize, 90usize];
const FN_164_CALLEES: &[usize] = &[0usize, 91usize];
const FN_165_CALLEES: &[usize] = &[0usize, 156usize];
const FN_166_CALLEES: &[usize] = &[0usize, 156usize];
const FN_167_CALLEES: &[usize] = &[0usize, 0usize];
const FN_168_CALLEES: &[usize] = &[0usize, 1usize, 156usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 156usize];
const FN_170_CALLEES: &[usize] = &[0usize, 156usize];
const FN_171_CALLEES: &[usize] = &[0usize, 54usize];
const FN_172_CALLEES: &[usize] = &[0usize];
const FN_173_GLOBALS: &[usize] = &[23usize];
const FN_173_CALLEES: &[usize] = &[0usize, 58usize, 2usize, 8usize];
const FN_174_CALLEES: &[usize] = &[0usize];
const FN_175_GLOBALS: &[usize] = &[23usize];
const FN_175_CALLEES: &[usize] = &[0usize, 60usize, 2usize, 8usize];
const FN_176_CALLEES: &[usize] = &[0usize, 53usize, 9usize, 143usize, 144usize, 1usize];
const FN_177_CALLEES: &[usize] = &[0usize, 9usize, 2usize, 151usize, 0usize, 143usize, 144usize, 53usize, 9usize, 20usize, 160usize, 152usize];
const FN_178_CALLEES: &[usize] = &[0usize, 1usize, 7usize, 0usize, 158usize];
const FN_179_CALLEES: &[usize] = &[0usize, 7usize, 9usize, 2usize, 0usize, 0usize, 158usize];
const FN_180_CALLEES: &[usize] = &[0usize, 3usize, 156usize, 19usize, 153usize, 1usize, 154usize, 155usize, 156usize, 0usize, 19usize, 17usize, 151usize, 144usize, 2usize, 52usize, 1usize];
const FN_181_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 19usize, 153usize, 156usize, 3usize, 157usize, 158usize, 155usize, 1usize, 0usize, 158usize];
const FN_182_CALLEES: &[usize] = &[0usize, 59usize, 54usize, 156usize];
const FN_183_CALLEES: &[usize] = &[0usize, 65usize, 54usize, 156usize];
const FN_184_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 19usize, 56usize, 59usize, 60usize, 158usize];
const FN_185_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 59usize, 158usize];
const FN_186_GLOBALS: &[usize] = &[8usize];
const FN_186_CALLEES: &[usize] = &[0usize, 142usize, 54usize, 55usize, 156usize, 13usize, 3usize, 12usize, 8usize, 144usize, 1usize, 20usize, 2usize, 17usize, 158usize];
const FN_187_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_188_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_189_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 54usize, 3usize, 6usize, 4usize, 19usize, 156usize, 144usize, 152usize, 2usize, 158usize];
const FN_190_CALLEES: &[usize] = &[0usize, 59usize];
const FN_191_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 1usize];
const FN_192_CALLEES: &[usize] = &[0usize, 20usize, 68usize, 0usize];
const FN_193_CALLEES: &[usize] = &[0usize, 3usize, 156usize, 20usize, 59usize, 1usize];
const FN_194_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 156usize, 7usize, 1usize, 158usize, 9usize, 2usize];
const FN_195_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 156usize, 20usize, 59usize, 13usize, 158usize, 3usize];
const FN_196_CALLEES: &[usize] = &[0usize, 1usize, 156usize, 20usize, 59usize, 60usize, 61usize, 7usize, 158usize, 143usize, 160usize, 2usize];
const FN_197_GLOBALS: &[usize] = &[8usize];
const FN_197_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 156usize, 19usize, 0usize, 17usize];
const FN_198_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 156usize, 1usize, 5usize, 69usize, 7usize, 158usize, 143usize, 160usize, 152usize, 156usize, 2usize];
const FN_199_CALLEES: &[usize] = &[0usize, 19usize, 153usize, 154usize, 155usize, 156usize];
const FN_200_CALLEES: &[usize] = &[0usize, 156usize, 6usize, 159usize, 160usize, 7usize, 19usize, 5usize, 0usize, 158usize];
const FN_201_CALLEES: &[usize] = &[0usize, 53usize];
const FN_202_CALLEES: &[usize] = &[0usize, 20usize, 156usize, 3usize];
const FN_203_CALLEES: &[usize] = &[0usize, 7usize, 156usize];
const FN_204_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 20usize, 3usize, 1usize, 158usize, 2usize, 7usize, 161usize];
const FN_205_CALLEES: &[usize] = &[0usize, 156usize, 2usize, 0usize, 1usize, 13usize, 4usize, 20usize, 158usize];
const FN_206_CALLEES: &[usize] = &[0usize, 52usize];
const FN_207_CALLEES: &[usize] = &[0usize];
const FN_208_CALLEES: &[usize] = &[0usize];
const FN_209_CALLEES: &[usize] = &[0usize];
const FN_210_CALLEES: &[usize] = &[0usize];
const FN_211_CALLEES: &[usize] = &[0usize];
const FN_212_CALLEES: &[usize] = &[0usize];
const FN_213_CALLEES: &[usize] = &[0usize, 157usize, 158usize, 154usize];
const FN_214_GLOBALS: &[usize] = &[25usize, 26usize, 27usize];
const FN_214_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 3usize];
const FN_215_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 77usize, 2usize, 3usize, 79usize, 108usize, 158usize];
const FN_216_CALLEES: &[usize] = &[0usize, 160usize, 156usize];
const FN_217_CALLEES: &[usize] = &[0usize, 156usize, 149usize];
const FN_218_CALLEES: &[usize] = &[0usize, 59usize];
const FN_219_CALLEES: &[usize] = &[0usize, 2usize, 156usize, 1usize, 20usize, 59usize];
const FN_220_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 1usize, 1usize, 8usize];
const FN_221_GLOBALS: &[usize] = &[5usize];
const FN_221_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 59usize, 1usize, 156usize, 3usize, 2usize, 7usize, 4usize, 158usize];
const FN_222_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 59usize, 1usize, 3usize, 54usize, 2usize, 7usize, 4usize, 158usize];
const FN_223_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 59usize, 1usize, 7usize, 3usize, 8usize, 156usize, 158usize];
const FN_224_CALLEES: &[usize] = &[0usize, 20usize, 1usize, 13usize, 4usize, 158usize];
const FN_225_CALLEES: &[usize] = &[0usize, 83usize, 13usize, 2usize, 1usize, 3usize, 158usize, 1usize, 7usize, 163usize, 156usize];
const FN_226_CALLEES: &[usize] = &[0usize, 104usize];
const FN_227_CALLEES: &[usize] = &[0usize];
const FN_228_GLOBALS: &[usize] = &[5usize];
const FN_228_CALLEES: &[usize] = &[0usize, 63usize, 161usize, 64usize, 156usize, 81usize];
const FN_229_CALLEES: &[usize] = &[0usize, 161usize];
const FN_230_CALLEES: &[usize] = &[0usize, 156usize, 1usize, 20usize, 59usize, 1usize, 80usize, 0usize, 0usize, 2usize];
const FN_231_CALLEES: &[usize] = &[0usize, 71usize, 156usize, 3usize, 3usize, 7usize];
const FN_232_CALLEES: &[usize] = &[0usize, 71usize, 156usize, 3usize];
const FN_233_CALLEES: &[usize] = &[0usize, 87usize, 156usize];
const FN_234_CALLEES: &[usize] = &[0usize, 87usize, 156usize];
const FN_235_CALLEES: &[usize] = &[0usize, 87usize, 156usize];
const FN_236_CALLEES: &[usize] = &[0usize, 87usize, 156usize];
const FN_237_CALLEES: &[usize] = &[0usize, 42usize, 72usize, 156usize];
const FN_238_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 72usize];
const FN_239_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 13usize, 72usize];
const FN_240_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 6usize, 72usize];
const FN_241_CALLEES: &[usize] = &[0usize, 156usize, 7usize, 71usize, 2usize, 4usize, 7usize, 15usize, 13usize];
const FN_242_CALLEES: &[usize] = &[0usize, 156usize, 7usize, 71usize, 5usize, 3usize, 7usize, 3usize, 0usize, 8usize];
const FN_243_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 156usize, 3usize, 158usize];
const FN_244_CALLEES: &[usize] = &[0usize, 156usize, 142usize, 72usize, 13usize, 4usize, 28usize, 6usize, 3usize, 27usize, 158usize, 97usize];
const FN_245_CALLEES: &[usize] = &[0usize, 156usize, 72usize, 13usize, 0usize, 3usize, 158usize, 97usize];
const FN_246_CALLEES: &[usize] = &[0usize, 7usize, 156usize, 71usize, 142usize, 9usize, 4usize, 3usize];
const FN_247_CALLEES: &[usize] = &[0usize, 84usize, 100usize];
const FN_248_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 98usize, 164usize, 82usize];
const FN_249_CALLEES: &[usize] = &[0usize, 7usize, 156usize, 71usize, 142usize, 9usize, 4usize, 13usize, 72usize, 10usize, 0usize];
const FN_250_CALLEES: &[usize] = &[0usize, 84usize, 103usize];
const FN_251_CALLEES: &[usize] = &[0usize, 87usize, 156usize, 99usize, 164usize, 0usize, 98usize, 82usize];
const FN_252_CALLEES: &[usize] = &[0usize, 156usize];
const FN_253_CALLEES: &[usize] = &[0usize];
const FN_254_CALLEES: &[usize] = &[0usize];
const FN_255_CALLEES: &[usize] = &[0usize, 63usize];
const FN_256_CALLEES: &[usize] = &[0usize, 64usize, 156usize];
const FN_257_CALLEES: &[usize] = &[0usize, 156usize, 110usize];
const FN_258_CALLEES: &[usize] = &[0usize, 156usize, 104usize];
const FN_259_CALLEES: &[usize] = &[0usize, 156usize, 7usize, 5usize, 20usize, 1usize, 158usize];
const FN_260_CALLEES: &[usize] = &[0usize, 20usize, 156usize];
const FN_261_CALLEES: &[usize] = &[0usize, 19usize, 156usize];
const FN_262_CALLEES: &[usize] = &[0usize, 13usize, 94usize, 3usize, 158usize];
const FN_263_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 162usize];
const FN_264_CALLEES: &[usize] = &[0usize, 1usize, 155usize];
const FN_265_CALLEES: &[usize] = &[0usize, 142usize];
const FN_266_CALLEES: &[usize] = &[0usize, 113usize, 13usize, 4usize, 3usize, 158usize];
const FN_267_CALLEES: &[usize] = &[0usize, 162usize];
const FN_268_CALLEES: &[usize] = &[0usize, 112usize];
const FN_269_GLOBALS: &[usize] = &[29usize, 30usize];
const FN_269_CALLEES: &[usize] = &[0usize, 5usize, 3usize];
const FN_270_CALLEES: &[usize] = &[0usize, 156usize, 142usize, 7usize, 4usize, 28usize, 4usize, 2usize, 27usize, 158usize, 1usize];
const FN_271_CALLEES: &[usize] = &[0usize, 71usize, 156usize, 5usize, 7usize, 2usize, 116usize, 5usize, 158usize, 7usize];
const FN_272_CALLEES: &[usize] = &[0usize, 71usize, 0usize];
const FN_273_CALLEES: &[usize] = &[0usize, 0usize];
const FN_274_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 3usize, 158usize];
const FN_275_CALLEES: &[usize] = &[0usize, 4usize, 20usize, 156usize, 113usize];
const FN_276_CALLEES: &[usize] = &[0usize, 4usize, 20usize, 156usize, 113usize, 13usize, 4usize, 3usize, 158usize, 1usize];
const FN_277_CALLEES: &[usize] = &[0usize, 116usize, 13usize, 4usize, 3usize, 158usize];
const FN_278_GLOBALS: &[usize] = &[24usize];
const FN_278_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 115usize];
const FN_279_GLOBALS: &[usize] = &[29usize, 30usize];
const FN_279_CALLEES: &[usize] = &[0usize, 71usize, 5usize, 3usize];
const FN_280_CALLEES: &[usize] = &[0usize, 1usize, 157usize, 158usize, 154usize];
const FN_281_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 156usize, 4usize, 4usize, 2usize, 158usize];
const FN_282_CALLEES: &[usize] = &[0usize, 114usize, 13usize, 156usize, 3usize, 162usize, 158usize];
const FN_283_CALLEES: &[usize] = &[0usize, 156usize, 122usize];
const FN_284_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 162usize];
const FN_285_CALLEES: &[usize] = &[0usize, 59usize];
const FN_286_CALLEES: &[usize] = &[0usize, 59usize];
const FN_287_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_288_CALLEES: &[usize] = &[0usize, 2usize, 7usize, 156usize];
const FN_289_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 156usize, 4usize, 4usize, 2usize, 158usize, 1usize, 154usize, 6usize, 112usize, 107usize];
const FN_290_CALLEES: &[usize] = &[0usize, 156usize, 159usize, 122usize, 0usize, 162usize, 4usize, 13usize, 3usize, 158usize];
const FN_291_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_292_GLOBALS: &[usize] = &[24usize, 32usize];
const FN_292_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 5usize];
const FN_293_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_294_CALLEES: &[usize] = &[0usize, 3usize, 73usize];
const FN_295_GLOBALS: &[usize] = &[24usize];
const FN_295_CALLEES: &[usize] = &[0usize, 59usize, 76usize];
const FN_296_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 162usize, 159usize, 122usize, 71usize, 115usize];
const FN_297_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 131usize];
const FN_298_CALLEES: &[usize] = &[0usize, 127usize, 156usize, 0usize, 59usize];
const FN_299_GLOBALS: &[usize] = &[24usize];
const FN_299_CALLEES: &[usize] = &[0usize, 59usize];
const FN_300_GLOBALS: &[usize] = &[24usize];
const FN_300_CALLEES: &[usize] = &[0usize, 59usize, 0usize, 156usize, 0usize, 2usize, 162usize];
const FN_301_CALLEES: &[usize] = &[0usize, 3usize, 74usize];
const FN_302_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_303_GLOBALS: &[usize] = &[24usize];
const FN_303_CALLEES: &[usize] = &[0usize, 59usize, 75usize];
const FN_304_GLOBALS: &[usize] = &[24usize];
const FN_304_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 2usize, 0usize, 105usize, 61usize, 106usize];
const FN_305_CALLEES: &[usize] = &[0usize, 6usize, 156usize, 165usize];
const FN_306_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_307_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_308_CALLEES: &[usize] = &[0usize, 4usize, 156usize, 162usize, 7usize, 71usize, 4usize, 2usize, 4usize, 2usize, 158usize];
const FN_309_CALLEES: &[usize] = &[0usize, 13usize, 59usize, 156usize, 3usize, 158usize];
const FN_310_GLOBALS: &[usize] = &[24usize];
const FN_310_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 122usize, 159usize, 61usize, 13usize, 3usize, 158usize];
const FN_311_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_312_GLOBALS: &[usize] = &[28usize];
const FN_312_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 3usize, 158usize];
const FN_313_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 156usize, 162usize, 3usize, 158usize];
const FN_314_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 162usize];
const FN_315_CALLEES: &[usize] = &[0usize, 20usize, 156usize, 111usize];
const FN_316_CALLEES: &[usize] = &[0usize, 20usize, 156usize, 13usize, 4usize, 3usize, 158usize, 1usize];
const FN_317_CALLEES: &[usize] = &[0usize, 137usize, 3usize, 2usize, 156usize, 63usize, 86usize, 165usize, 122usize, 64usize, 124usize, 0usize];
const FN_318_CALLEES: &[usize] = &[0usize, 156usize, 120usize, 0usize, 162usize, 122usize, 71usize];
const FN_319_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 3usize, 72usize, 162usize, 158usize, 120usize, 0usize, 4usize, 122usize];
const FN_320_GLOBALS: &[usize] = &[24usize];
const FN_320_CALLEES: &[usize] = &[0usize, 119usize, 156usize, 13usize, 0usize, 59usize, 3usize, 118usize, 0usize, 154usize, 4usize, 3usize, 7usize, 4usize, 1usize, 158usize];
const FN_321_CALLEES: &[usize] = &[0usize, 121usize, 155usize, 156usize, 2usize];
const FN_322_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 3usize, 4usize, 158usize, 120usize, 0usize, 162usize, 159usize, 122usize, 71usize];
const FN_323_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 3usize, 1usize, 4usize, 158usize, 120usize, 0usize, 162usize, 122usize, 71usize, 159usize, 14usize];
const FN_324_CALLEES: &[usize] = &[0usize, 156usize, 72usize, 0usize];
const FN_325_CALLEES: &[usize] = &[0usize, 0usize, 156usize];
const FN_326_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 13usize, 72usize, 3usize, 158usize];
const FN_327_CALLEES: &[usize] = &[0usize, 115usize, 121usize, 154usize, 156usize, 0usize, 162usize, 72usize, 0usize, 0usize];
const FN_328_CALLEES: &[usize] = &[0usize, 162usize, 156usize, 71usize, 13usize, 3usize, 21usize, 72usize, 2usize, 113usize, 114usize, 3usize, 2usize];
const FN_329_GLOBALS: &[usize] = &[28usize];
const FN_329_CALLEES: &[usize] = &[0usize, 13usize, 71usize, 3usize, 156usize, 21usize, 72usize, 2usize, 113usize, 114usize, 3usize, 2usize];
const FN_330_CALLEES: &[usize] = &[0usize, 156usize, 3usize, 124usize, 71usize, 115usize, 121usize, 154usize, 140usize, 2usize, 135usize, 127usize, 0usize, 59usize];
const FN_331_CALLEES: &[usize] = &[0usize, 71usize, 113usize, 156usize, 114usize, 3usize, 124usize, 115usize, 15usize, 154usize];
const FN_332_CALLEES: &[usize] = &[0usize, 156usize, 6usize];
const FN_333_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 7usize];
const FN_334_GLOBALS: &[usize] = &[24usize, 34usize, 29usize];
const FN_334_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 0usize, 59usize, 3usize, 73usize, 71usize, 0usize, 154usize, 4usize, 61usize, 74usize, 115usize, 1usize, 5usize, 2usize, 158usize];
const FN_335_CALLEES: &[usize] = &[0usize, 147usize, 156usize, 0usize];
const FN_336_CALLEES: &[usize] = &[0usize, 10usize, 149usize];
const FN_337_GLOBALS: &[usize] = &[24usize, 34usize, 29usize];
const FN_337_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 73usize, 61usize, 74usize, 71usize, 115usize, 5usize, 2usize];
const FN_338_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 3usize, 72usize, 162usize, 158usize, 137usize, 63usize, 86usize, 165usize, 122usize, 6usize, 64usize, 159usize, 70usize];
const FN_339_CALLEES: &[usize] = &[0usize, 155usize, 156usize, 64usize, 122usize];
const FN_340_CALLEES: &[usize] = &[0usize, 130usize, 149usize];
const FN_341_CALLEES: &[usize] = &[0usize, 9usize, 149usize];
const FN_342_CALLEES: &[usize] = &[0usize, 86usize, 156usize, 165usize, 122usize, 6usize, 64usize, 159usize, 70usize];
const FN_343_CALLEES: &[usize] = &[0usize, 156usize, 64usize, 122usize];
const FN_344_CALLEES: &[usize] = &[0usize, 156usize, 102usize, 63usize, 72usize, 13usize, 3usize, 162usize, 158usize, 7usize, 5usize, 130usize];
const FN_345_CALLEES: &[usize] = &[0usize, 138usize, 127usize, 156usize, 63usize, 9usize];
const FN_346_CALLEES: &[usize] = &[0usize, 156usize, 72usize, 0usize, 71usize, 115usize, 122usize, 154usize, 144usize, 120usize];
const FN_347_CALLEES: &[usize] = &[0usize, 156usize, 3usize, 71usize, 115usize, 122usize, 154usize, 144usize, 120usize];
const FN_348_CALLEES: &[usize] = &[0usize, 72usize, 156usize, 3usize, 71usize, 115usize, 122usize, 154usize, 121usize, 112usize];
const FN_349_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 71usize, 115usize, 11usize];
const FN_350_GLOBALS: &[usize] = &[24usize];
const FN_350_CALLEES: &[usize] = &[0usize, 119usize, 156usize, 13usize, 0usize, 59usize, 3usize, 118usize, 71usize, 113usize, 2usize, 154usize, 11usize, 4usize, 158usize];
const FN_351_GLOBALS: &[usize] = &[24usize];
const FN_351_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 0usize, 59usize, 3usize, 61usize, 158usize];
const FN_352_CALLEES: &[usize] = &[0usize, 71usize, 113usize, 156usize, 121usize, 155usize, 0usize, 59usize, 134usize, 129usize, 142usize, 143usize, 114usize, 13usize, 154usize, 14usize];
const FN_353_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_354_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_355_GLOBALS: &[usize] = &[24usize];
const FN_355_CALLEES: &[usize] = &[0usize, 0usize, 156usize, 0usize, 61usize, 59usize, 0usize];
const FN_356_CALLEES: &[usize] = &[0usize, 0usize, 156usize, 0usize];
const FN_357_CALLEES: &[usize] = &[0usize, 71usize, 113usize, 75usize, 156usize, 121usize, 155usize, 129usize, 142usize, 143usize, 130usize, 114usize, 2usize];
const FN_358_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 0usize, 71usize, 142usize, 3usize, 158usize];
const FN_359_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 3usize, 124usize, 71usize, 115usize, 122usize, 154usize, 0usize, 142usize, 3usize, 158usize];
const FN_360_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 123usize, 115usize, 114usize, 72usize, 0usize, 71usize, 122usize, 154usize, 0usize, 162usize, 124usize, 142usize, 3usize, 158usize];
const FN_361_CALLEES: &[usize] = &[0usize, 128usize, 154usize, 156usize, 155usize, 141usize, 64usize, 122usize, 138usize, 2usize, 135usize, 134usize, 136usize, 0usize, 162usize, 6usize];
const FN_362_CALLEES: &[usize] = &[0usize, 113usize, 156usize, 122usize, 126usize, 148usize, 155usize, 114usize, 15usize, 0usize];
const FN_363_CALLEES: &[usize] = &[0usize, 113usize, 156usize, 122usize, 121usize, 154usize, 155usize, 0usize, 59usize, 114usize, 159usize, 126usize, 148usize, 2usize, 15usize, 0usize];
const FN_364_CALLEES: &[usize] = &[0usize, 2usize, 156usize, 122usize, 0usize, 4usize, 159usize, 162usize, 118usize, 71usize, 122usize, 154usize, 129usize, 11usize, 121usize, 59usize, 134usize, 119usize, 2usize];
const FN_365_CALLEES: &[usize] = &[0usize, 127usize, 156usize, 159usize, 122usize, 0usize, 162usize, 71usize, 2usize, 4usize, 13usize, 3usize, 7usize, 4usize, 158usize, 12usize, 138usize];
const FN_366_GLOBALS: &[usize] = &[26usize, 27usize];
const FN_366_CALLEES: &[usize] = &[0usize, 156usize, 3usize, 5usize, 142usize, 0usize];
const FN_367_CALLEES: &[usize] = &[0usize, 1usize, 154usize];
const FN_368_CALLEES: &[usize] = &[0usize, 72usize, 156usize, 3usize, 71usize, 115usize, 122usize, 154usize, 144usize, 151usize];
const FN_369_GLOBALS: &[usize] = &[25usize];
const FN_369_CALLEES: &[usize] = &[0usize, 71usize, 3usize, 156usize, 5usize, 150usize, 0usize, 115usize, 1usize, 135usize];
const FN_370_CALLEES: &[usize] = &[0usize, 72usize, 13usize, 156usize, 3usize, 162usize, 4usize, 158usize];
const FN_371_CALLEES: &[usize] = &[0usize, 115usize, 156usize, 159usize, 122usize, 146usize, 20usize, 4usize, 142usize];
const FN_372_CALLEES: &[usize] = &[0usize, 156usize];
const FN_373_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 3usize, 1usize, 158usize];
const FN_374_CALLEES: &[usize] = &[0usize, 0usize, 20usize, 156usize, 142usize];
const FN_375_CALLEES: &[usize] = &[0usize, 0usize, 20usize, 156usize, 142usize, 13usize, 4usize, 3usize, 158usize, 1usize];
const FN_376_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_377_CALLEES: &[usize] = &[0usize, 156usize, 4usize, 12usize];
const FN_378_CALLEES: &[usize] = &[0usize, 72usize, 3usize, 156usize, 124usize, 71usize, 115usize, 1usize, 0usize, 154usize];
const FN_379_GLOBALS: &[usize] = &[25usize, 26usize, 27usize];
const FN_379_CALLEES: &[usize] = &[0usize, 71usize, 3usize, 5usize, 156usize, 140usize, 125usize, 77usize, 2usize, 72usize, 4usize, 0usize, 113usize, 141usize];
const FN_380_GLOBALS: &[usize] = &[25usize];
const FN_380_CALLEES: &[usize] = &[0usize, 2usize, 2usize, 156usize, 0usize, 162usize, 71usize, 4usize, 4usize, 13usize, 3usize, 7usize, 4usize, 158usize, 12usize, 59usize, 0usize, 114usize, 154usize, 12usize];
const FN_381_CALLEES: &[usize] = &[0usize, 122usize, 156usize, 155usize, 152usize, 13usize, 0usize, 154usize, 4usize, 158usize];
const FN_382_CALLEES: &[usize] = &[0usize, 108usize, 153usize, 107usize];
const FN_383_CALLEES: &[usize] = &[0usize, 110usize, 154usize, 109usize, 156usize];
const FN_384_CALLEES: &[usize] = &[156usize];
const FN_406_CALLEES: &[usize] = &[156usize];
const FN_407_CALLEES: &[usize] = &[156usize];
const FN_410_CALLEES: &[usize] = &[156usize];
const FN_413_CALLEES: &[usize] = &[148usize];
const FN_415_CALLEES: &[usize] = &[156usize];
const FN_418_CALLEES: &[usize] = &[156usize];
const FN_427_CALLEES: &[usize] = &[156usize];
const FN_428_CALLEES: &[usize] = &[156usize];
const FN_431_CALLEES: &[usize] = &[156usize];
const FN_433_CALLEES: &[usize] = &[156usize];
const FN_434_CALLEES: &[usize] = &[156usize];
const FN_436_CALLEES: &[usize] = &[156usize];
const FN_437_CALLEES: &[usize] = &[156usize];
const FN_438_CALLEES: &[usize] = &[162usize];
const FN_440_CALLEES: &[usize] = &[161usize];
const FN_441_CALLEES: &[usize] = &[156usize];
const FN_443_CALLEES: &[usize] = &[156usize];
const FN_447_CALLEES: &[usize] = &[0usize, 156usize, 155usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b817d5743d83, step: None, globals: &[], callees: FN_323_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_91042a9fd245, step: None, globals: &[], callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_435afa3fa411, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_435afa3fa411_step), globals: &[], callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_9bdb6ea79e7a, step: None, globals: &[], callees: FN_360_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_d517268cb3f2, step: None, globals: &[], callees: FN_378_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_991075b9937e, step: None, globals: &[], callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_59871c6cc259, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_59871c6cc259_step), globals: &[], callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_269ed3315896, step: None, globals: &[], callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5b6ec500f6f8, step: None, globals: &[], callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_0ac5780a4512, step: None, globals: &[], callees: FN_375_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_dcfb91efad95, step: None, globals: &[], callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_90e532a43c49, step: Some(ctb_wasm_sub_85899_99792_5::ChunkFns::f_90e532a43c49_step), globals: &[], callees: FN_363_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da2266d64bd1, step: None, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_7b0537c5e408, step: None, globals: &[], callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_d415e1a0e1ef, step: None, globals: FN_320_GLOBALS, callees: FN_320_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_da7c25e54a34, step: None, globals: &[], callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0f40f7ed4a49, step: None, globals: &[], callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_0797209896bd, step: None, globals: &[], callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5854868cae17, step: None, globals: &[], callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_7c8534d6ce9f, step: Some(ctb_wasm_sub_85900_04292::ChunkFns::f_7c8534d6ce9f_step), globals: &[], callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_3da758d6a373, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_3da758d6a373_step), globals: &[], callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_ce275cd22a80, step: None, globals: &[], callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_a62a7501dc4c, step: None, globals: &[], callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_bff74eab5e9d, step: None, globals: FN_350_GLOBALS, callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_99b30a2f8023, step: None, globals: FN_351_GLOBALS, callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_7b5065e5ca9e, step: None, globals: &[], callees: FN_361_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_b91d5387f1ea, step: None, globals: FN_334_GLOBALS, callees: FN_334_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_b74a6895c4be, step: None, globals: FN_379_GLOBALS, callees: FN_379_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_5c635410bddb, step: None, globals: &[], callees: FN_381_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a7e73fa05f05, step: None, globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5c06f1814f81, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8ba6a77ef47c, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94_step), globals: FN_87_GLOBALS, callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5b9a8ea9dc49, step: None, globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_90_GLOBALS, callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_91_GLOBALS, callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4f67b78c75ce, step: None, globals: FN_92_GLOBALS, callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_59e94571c701, step: None, globals: FN_93_GLOBALS, callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7b2c35be9d49, step: None, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_74a9fa2bfe0a, step: None, globals: FN_99_GLOBALS, callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4fbf59feb15f, step: None, globals: FN_100_GLOBALS, callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd26bdb27e07, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2e4d9f5b106a, step: None, globals: FN_116_GLOBALS, callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705_step), globals: &[], callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_98dff3b8d075, step: None, globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6d4f85b73052, step: None, globals: &[], callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b877ff870bd7, step: None, globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c98619de64a4, step: None, globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_194959f8417c, step: None, globals: &[], callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_932fef2939d1, step: None, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_09800fe9ca29, step: None, globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5_step), globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67_step), globals: &[], callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b_step), globals: FN_147_GLOBALS, callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388_step), globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f_step), globals: &[], callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3d62550f8c7b, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_7b2673a6e437, step: None, globals: &[], callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_177e46f9a897, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9aaed9dd0ad1, step: None, globals: FN_153_GLOBALS, callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8f8506d6df3c, step: None, globals: &[], callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50_step), globals: &[], callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4d14c603695c, step: None, globals: &[], callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a_step), globals: &[], callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d1b11ed3f241, step: None, globals: &[], callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_8950e55cf334, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_04b5dc12a38b, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_dbf6166cb0a4, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_aec8a7332769, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2e367e131bdc, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_12070b02595d, step: None, globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2ffc4f64548a, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_fdd54a07dc94, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_cd08df52955e, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_d9a21be549c4, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_d9a21be549c4_step), globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_9f4c4c0374ea, step: None, globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_6bc112fd1abb, step: None, globals: &[], callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2daa493a7686, step: None, globals: &[], callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b52072b004d7, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_b52072b004d7_step), globals: &[], callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b96fbe172a93, step: None, globals: &[], callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_e4005556be57, step: None, globals: &[], callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5ce2792a1f1f, step: None, globals: FN_329_GLOBALS, callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_c16f79ef7d64, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_c16f79ef7d64_step), globals: &[], callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_d3f25ae6c9ba, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_d3f25ae6c9ba_step), globals: &[], callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_046c7d06473a, step: None, globals: &[], callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_08eeae167496, step: Some(ctb_wasm_sub_85899_99792_5::ChunkFns::f_08eeae167496_step), globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_332ff1f852b1, step: None, globals: &[], callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_2bee69eae73b, step: None, globals: &[], callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_24f235dea10b, step: None, globals: &[], callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_8deab181b043, step: None, globals: &[], callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_bfe5de2566e2, step: None, globals: &[], callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_dfff0766e49b, step: None, globals: &[], callees: FN_368_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6aaeb26bd959, step: None, globals: FN_369_GLOBALS, callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_1cdb84a44567, step: None, globals: &[], callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_991400c9c88c, step: None, globals: &[], callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_9817a965a0ec, step: None, globals: &[], callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_63ba69e7ea54, step: None, globals: &[], callees: FN_374_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_0458d7b64eaa, step: None, globals: &[], callees: FN_377_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_413_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6b201c7793d9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0135d9aa351d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_05275c674cef, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_17e7d6020573, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ea9d9ce995ad, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d173a6c779a9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_21fc3127218b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_364f639db195, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_434_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_438_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_440_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_443_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3703e1ea6014, step: None, globals: &[], callees: FN_42_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_069bfa53719d, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_410_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_418_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_428_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_431_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_436_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_7c382c975385, step: None, globals: &[], callees: FN_316_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_a9b354a3b929, step: Some(ctb_wasm_sub_85900_04292::ChunkFns::f_a9b354a3b929_step), globals: FN_300_GLOBALS, callees: FN_300_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_bf8c929a0c0b, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_9213231b1a98, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_55ae44798bb7, step: None, globals: &[], callees: FN_315_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_be535a04e70d, step: None, globals: &[], callees: FN_311_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_7bf55ae11c57, step: None, globals: &[], callees: FN_353_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_63d5328cb85d, step: None, globals: &[], callees: FN_354_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_23dba6d7dd06, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f681612d625d, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_1db5af19703a, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_e3c5746bce6c, step: None, globals: FN_355_GLOBALS, callees: FN_355_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ca2f44c9c36d, step: None, globals: &[], callees: FN_356_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_406_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_433_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_437_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b7aa7a0cf1a, step: None, globals: &[], callees: FN_199_CALLEES },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8d2498732f32, step: None, globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a_step), globals: &[], callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_6b0b72a523bd, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_e9d910f2850b, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_af70e6f6b98e, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2bd2a6484e4c, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f05c740771f1, step: None, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_686b6e76d75b, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_2e082b220194, step: None, globals: &[], callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_779cd80c722b, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6a5b733dfe02, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_1520f078f33c, step: None, globals: &[], callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_2dbdaa9f22ef, step: None, globals: &[], callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_226d7b6fab88, step: None, globals: FN_310_GLOBALS, callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_63d63a138a99, step: None, globals: &[], callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_ed0cd21837b5, step: None, globals: &[], callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_415_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_051d0f6d698c, step: None, globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_d34b5319eb40, step: None, globals: &[], callees: FN_287_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_91724bba92b0, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8784b6b05afe, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3de003086be6, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ad3879a41b90, step: None, globals: FN_68_GLOBALS, callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ba147d615bd8, step: None, globals: FN_69_GLOBALS, callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_70_GLOBALS, callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_71_GLOBALS, callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_72_GLOBALS, callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074_step), globals: FN_82_GLOBALS, callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8_step), globals: FN_83_GLOBALS, callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5d1809e7ac76, step: None, globals: FN_84_GLOBALS, callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5065397f1541, step: None, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3739361f4d86, step: None, globals: &[], callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8450c6613461, step: None, globals: &[], callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d665406e3926, step: None, globals: &[], callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bb49ba0df57a, step: None, globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8_step), globals: &[], callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab_step), globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64_step), globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e8d866d5258f, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_425cd097561c, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7_step), globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1_step), globals: FN_130_GLOBALS, callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_131_GLOBALS, callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_132_GLOBALS, callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c36970612d37, step: None, globals: FN_142_GLOBALS, callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0ad35ae415c3, step: None, globals: &[], callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e35c60480e6f, step: None, globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311_step), globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0f10e0a30bb9, step: None, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae102363b7e9, step: None, globals: FN_173_GLOBALS, callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_57f7b3f30fad, step: None, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_917f968a4d01, step: None, globals: FN_175_GLOBALS, callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_afc9c260653b, step: None, globals: &[], callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ecbcd2f7b6b1, step: None, globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f951fcb23ee0, step: None, globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_fb3aea01b1b3, step: None, globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4c16c9740699, step: None, globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_01311bf54532, step: None, globals: &[], callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_75975c09d77c, step: None, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_353248f84b3c, step: None, globals: FN_197_GLOBALS, callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_97575159cb9b, step: None, globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_ef343691739d, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_015f9073be43, step: None, globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_a70e338d47a6, step: None, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4d70bf5b84f6, step: None, globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_2c4dd4deba78, step: None, globals: FN_214_GLOBALS, callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_a633aa78ba0f, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5c11e72c9404, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_893b80a6c42d, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4526cf51de46, step: None, globals: FN_221_GLOBALS, callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_6b05a37ac1fc, step: None, globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f70fe3715667, step: None, globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4c7e2ea3afe7, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_4c7e2ea3afe7_step), globals: FN_228_GLOBALS, callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_c675129cb49a, step: None, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2cbd5487bc41, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_d80fdede095e, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_d80fdede095e_step), globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_277cb44041a6, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_946613f73e82, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b9ce76c70f81, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_78b7f76e460f, step: None, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_14486b61afd1, step: None, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_624323577f60, step: None, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_69a671db8554, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0183d77b7d63, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0183d77b7d63_step), globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6d0e7c9d7845, step: None, globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0a9a4785c60a, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0a9a4785c60a_step), globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ef8b50543f8d, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_ef8b50543f8d_step), globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5d83dd576e51, step: None, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_674b7c311096, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_674b7c311096_step), globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_39e42491238e, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_32eeb58b33eb, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_32eeb58b33eb_step), globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_ff549a208b37, step: None, globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_47accd0da995, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4907ab3a3b02, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_4907ab3a3b02_step), globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4907ab3a3b02, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_4907ab3a3b02_step), globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6475fa024a46, step: None, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_13380c453510, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_68399f191b75, step: None, globals: FN_269_GLOBALS, callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_b929a22c04da, step: None, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_82f74da807e0, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_82f74da807e0_step), globals: &[], callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_39a5a4c96503, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_39a5a4c96503_step), globals: FN_278_GLOBALS, callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_b79fbdbb0255, step: None, globals: FN_279_GLOBALS, callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_aad5346ca32a, step: None, globals: &[], callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_c5cf3b94cb66, step: None, globals: &[], callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7db34f0f0aaa, step: None, globals: &[], callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_13f1e942dbfa, step: None, globals: &[], callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_52638b574c01, step: None, globals: &[], callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b7ba489a6aae, step: None, globals: &[], callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_8f78088c7159, step: None, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4f7eecfe58d8, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_ebe895c80e09, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_a6b6e44380da, step: None, globals: &[], callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_98d4f7574afc, step: None, globals: FN_292_GLOBALS, callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_2e3c70c83131, step: None, globals: &[], callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d_step), globals: &[], callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db_step), globals: FN_295_GLOBALS, callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_898733027aaf, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_898733027aaf_step), globals: &[], callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_49acadc9945d, step: None, globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_bbddbcb13af0, step: None, globals: FN_299_GLOBALS, callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d_step), globals: &[], callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_d7254f2bac24, step: None, globals: &[], callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db_step), globals: FN_303_GLOBALS, callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_beec86d9526c, step: None, globals: FN_304_GLOBALS, callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_766c7cced40b, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_9d4377adb44a, step: None, globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5030769180d2, step: None, globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_754b80282c2c, step: None, globals: &[], callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_ab09ab8e028e, step: None, globals: &[], callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_406a367d13af, step: None, globals: &[], callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_30ba28b0780c, step: None, globals: FN_337_GLOBALS, callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_41a17872f38f, step: None, globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_da4d734404c1, step: None, globals: &[], callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_b1fe8061a79c, step: None, globals: FN_366_GLOBALS, callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_a22b85ae0512, step: None, globals: &[], callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_6514e37d666d, step: None, globals: &[], callees: FN_376_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_d4ddfac045bd, step: None, globals: FN_380_GLOBALS, callees: FN_380_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_76a9d0cc32a1, step: Some(ctb_wasm_sub_85900_04292::ChunkFns::f_76a9d0cc32a1_step), globals: &[], callees: FN_382_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_774b4930254a, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_774b4930254a_step), globals: &[], callees: FN_383_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_441_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_8e3732c17bba, step: None, globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_56e04e8bb4be, step: None, globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_2db8e1ab4828, step: None, globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_165_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e02f22d19586, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_edef68562519, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1cb2594471c2, step: None, globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7_step), globals: &[], callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9_step), globals: &[], callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_384_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_407_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_427_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_ddef7396f086, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_ef50be3052ea, step: None, globals: FN_312_GLOBALS, callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_8d196c50ff40, step: None, globals: &[], callees: FN_373_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_447_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85900_04292::ChunkFns::f_2598b6553aa7, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i64_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I64_RET_I32,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i64_ret_i32: BOUND_SIG_P_I32_I32_I64_RET_I32,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i64_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_RET_I64,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I64_I32_RET_I64,
    sig_p_i32_i64_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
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
    (2228243u128, [0x95, 0x4d, 0xa1, 0xc0, 0xe3, 0xc7, 0x06, 0x48, 0xdd, 0xac, 0xe0, 0xe7, 0xb7, 0x47, 0xd1, 0x83, 0xda, 0x7f, 0xe4, 0x4f, 0xd6, 0xd5, 0x03, 0x24, 0x5f, 0x1b, 0xbc, 0x38, 0x1d, 0xfd, 0xa8, 0x55]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85900_04292/f19@l8590029525",
    accounting_version: 2u32,
    wasm_sha256: [0x3a, 0x50, 0xb1, 0x81, 0xf5, 0xe9, 0xbd, 0x5d, 0x07, 0x12, 0xb4, 0x8e, 0xec, 0x8d, 0xa5, 0x2a, 0xc1, 0x42, 0x20, 0xa7, 0x7d, 0x96, 0xd0, 0x72, 0xcc, 0xd5, 0xab, 0xa6, 0xfc, 0xa3, 0x42, 0x2b],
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
    let g37: i32 = 256i32;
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
    vm.heap_ptr = g37;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24, g25, g26, g27, g28, g29, g30, g31, g32, g33, g34, g35, g36];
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

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize, 32usize, 33usize, 34usize, 35usize, 36usize];
const FN_0_CALLEES: &[usize] = &[156usize];
const FN_1_CALLEES: &[usize] = &[0usize, 156usize];
const FN_2_CALLEES: &[usize] = &[0usize, 156usize];
const FN_3_CALLEES: &[usize] = &[0usize, 156usize];
const FN_4_CALLEES: &[usize] = &[0usize, 156usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 156usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 8usize, 156usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 9usize, 156usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 156usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 10usize, 156usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 156usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 5usize, 156usize];
const FN_12_CALLEES: &[usize] = &[0usize, 142usize];
const FN_13_CALLEES: &[usize] = &[0usize, 142usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 156usize];
const FN_19_CALLEES: &[usize] = &[0usize, 156usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 156usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 156usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 142usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 156usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 156usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 156usize];
const FN_29_CALLEES: &[usize] = &[0usize, 156usize];
const FN_30_CALLEES: &[usize] = &[0usize, 156usize];
const FN_31_CALLEES: &[usize] = &[0usize, 156usize];
const FN_32_CALLEES: &[usize] = &[0usize, 156usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 143usize, 0usize, 156usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 143usize, 1usize, 156usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 156usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 156usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 143usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 143usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 144usize];
const FN_40_CALLEES: &[usize] = &[0usize, 144usize];
const FN_41_CALLEES: &[usize] = &[0usize, 144usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 143usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 156usize, 143usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 142usize, 156usize, 2usize, 157usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 145usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 156usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 156usize];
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
const FN_57_CALLEES: &[usize] = &[0usize, 156usize];
const FN_58_CALLEES: &[usize] = &[0usize, 156usize];
const FN_59_CALLEES: &[usize] = &[0usize, 0usize];
const FN_60_CALLEES: &[usize] = &[0usize];
const FN_61_CALLEES: &[usize] = &[0usize, 156usize];
const FN_62_CALLEES: &[usize] = &[0usize, 2usize];
const FN_63_CALLEES: &[usize] = &[0usize, 156usize];
const FN_64_CALLEES: &[usize] = &[0usize, 156usize];
const FN_65_CALLEES: &[usize] = &[0usize, 156usize];
const FN_66_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_66_CALLEES: &[usize] = &[0usize, 12usize, 156usize];
const FN_67_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_67_CALLEES: &[usize] = &[0usize, 14usize, 156usize, 13usize];
const FN_68_GLOBALS: &[usize] = &[1usize];
const FN_68_CALLEES: &[usize] = &[0usize, 156usize];
const FN_69_GLOBALS: &[usize] = &[1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 20usize, 156usize, 11usize];
const FN_70_GLOBALS: &[usize] = &[1usize];
const FN_70_CALLEES: &[usize] = &[0usize, 156usize];
const FN_71_GLOBALS: &[usize] = &[1usize];
const FN_71_CALLEES: &[usize] = &[0usize, 8usize, 156usize];
const FN_72_GLOBALS: &[usize] = &[1usize];
const FN_72_CALLEES: &[usize] = &[0usize, 9usize, 156usize];
const FN_73_CALLEES: &[usize] = &[0usize, 146usize];
const FN_74_CALLEES: &[usize] = &[0usize, 146usize];
const FN_75_CALLEES: &[usize] = &[0usize];
const FN_76_CALLEES: &[usize] = &[0usize, 40usize];
const FN_77_CALLEES: &[usize] = &[0usize, 40usize];
const FN_78_CALLEES: &[usize] = &[0usize, 40usize];
const FN_79_CALLEES: &[usize] = &[0usize, 13usize, 6usize, 12usize];
const FN_80_CALLEES: &[usize] = &[0usize, 13usize, 7usize, 12usize];
const FN_81_CALLEES: &[usize] = &[0usize, 13usize, 8usize, 12usize];
const FN_82_GLOBALS: &[usize] = &[15usize];
const FN_82_CALLEES: &[usize] = &[0usize, 45usize];
const FN_83_GLOBALS: &[usize] = &[8usize];
const FN_83_CALLEES: &[usize] = &[0usize, 14usize, 13usize, 7usize];
const FN_84_GLOBALS: &[usize] = &[18usize, 15usize, 1usize];
const FN_84_CALLEES: &[usize] = &[0usize, 146usize, 156usize, 25usize];
const FN_85_CALLEES: &[usize] = &[0usize, 44usize];
const FN_86_CALLEES: &[usize] = &[0usize, 45usize];
const FN_87_GLOBALS: &[usize] = &[15usize];
const FN_87_CALLEES: &[usize] = &[0usize, 146usize, 26usize, 11usize, 8usize, 14usize, 0usize, 3usize];
const FN_88_GLOBALS: &[usize] = &[15usize, 18usize, 17usize];
const FN_88_CALLEES: &[usize] = &[0usize, 146usize];
const FN_89_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_89_CALLEES: &[usize] = &[0usize, 47usize, 44usize, 156usize];
const FN_90_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_90_CALLEES: &[usize] = &[0usize, 48usize, 45usize, 156usize];
const FN_91_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_91_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 156usize];
const FN_92_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize, 1usize];
const FN_92_CALLEES: &[usize] = &[0usize, 146usize, 156usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_93_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize];
const FN_93_CALLEES: &[usize] = &[0usize, 146usize, 156usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_94_CALLEES: &[usize] = &[0usize, 55usize, 14usize, 156usize, 44usize, 45usize];
const FN_95_CALLEES: &[usize] = &[0usize, 156usize];
const FN_96_CALLEES: &[usize] = &[0usize, 156usize];
const FN_97_CALLEES: &[usize] = &[0usize, 156usize];
const FN_98_CALLEES: &[usize] = &[0usize, 156usize];
const FN_99_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_99_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 19usize, 12usize];
const FN_100_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_100_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 143usize, 1usize, 2usize];
const FN_101_CALLEES: &[usize] = &[0usize, 13usize, 9usize];
const FN_102_CALLEES: &[usize] = &[0usize, 13usize, 10usize];
const FN_103_CALLEES: &[usize] = &[0usize, 13usize, 11usize];
const FN_104_GLOBALS: &[usize] = &[18usize];
const FN_104_CALLEES: &[usize] = &[0usize, 146usize];
const FN_105_CALLEES: &[usize] = &[0usize, 27usize];
const FN_106_CALLEES: &[usize] = &[0usize, 51usize];
const FN_107_CALLEES: &[usize] = &[0usize, 52usize];
const FN_108_CALLEES: &[usize] = &[0usize, 53usize];
const FN_109_CALLEES: &[usize] = &[0usize, 54usize];
const FN_110_CALLEES: &[usize] = &[0usize, 50usize, 55usize];
const FN_111_CALLEES: &[usize] = &[0usize, 55usize];
const FN_112_CALLEES: &[usize] = &[0usize, 56usize];
const FN_113_CALLEES: &[usize] = &[0usize, 60usize];
const FN_114_CALLEES: &[usize] = &[0usize, 61usize];
const FN_115_CALLEES: &[usize] = &[0usize, 2usize, 16usize, 5usize];
const FN_116_GLOBALS: &[usize] = &[20usize];
const FN_116_CALLEES: &[usize] = &[0usize, 34usize, 156usize];
const FN_117_CALLEES: &[usize] = &[0usize];
const FN_118_GLOBALS: &[usize] = &[20usize];
const FN_118_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 156usize];
const FN_119_GLOBALS: &[usize] = &[20usize];
const FN_119_CALLEES: &[usize] = &[0usize, 156usize];
const FN_120_CALLEES: &[usize] = &[0usize, 36usize];
const FN_121_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 156usize, 71usize];
const FN_122_CALLEES: &[usize] = &[0usize, 26usize, 38usize, 14usize, 71usize];
const FN_123_CALLEES: &[usize] = &[0usize, 4usize, 71usize, 1usize];
const FN_124_CALLEES: &[usize] = &[0usize, 5usize];
const FN_125_GLOBALS: &[usize] = &[8usize];
const FN_125_CALLEES: &[usize] = &[0usize, 156usize, 16usize, 1usize, 0usize];
const FN_126_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 156usize, 41usize];
const FN_127_GLOBALS: &[usize] = &[15usize, 1usize, 18usize];
const FN_127_CALLEES: &[usize] = &[0usize, 41usize, 156usize, 0usize, 142usize, 18usize, 27usize];
const FN_128_GLOBALS: &[usize] = &[1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 42usize, 156usize, 2usize];
const FN_129_GLOBALS: &[usize] = &[1usize];
const FN_129_CALLEES: &[usize] = &[0usize, 42usize, 156usize, 3usize];
const FN_130_GLOBALS: &[usize] = &[1usize];
const FN_130_CALLEES: &[usize] = &[0usize, 42usize, 156usize, 4usize];
const FN_131_GLOBALS: &[usize] = &[1usize];
const FN_131_CALLEES: &[usize] = &[0usize, 43usize, 156usize, 20usize];
const FN_132_GLOBALS: &[usize] = &[1usize];
const FN_132_CALLEES: &[usize] = &[0usize, 43usize, 156usize, 21usize];
const FN_133_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 17usize, 1usize, 8usize, 0usize, 0usize, 1usize, 158usize, 71usize];
const FN_134_CALLEES: &[usize] = &[0usize, 2usize, 16usize];
const FN_135_CALLEES: &[usize] = &[0usize, 73usize, 159usize];
const FN_136_CALLEES: &[usize] = &[0usize, 147usize];
const FN_137_CALLEES: &[usize] = &[0usize, 147usize];
const FN_138_CALLEES: &[usize] = &[0usize, 74usize];
const FN_139_CALLEES: &[usize] = &[0usize, 74usize];
const FN_140_CALLEES: &[usize] = &[0usize, 74usize];
const FN_141_CALLEES: &[usize] = &[0usize, 74usize];
const FN_142_GLOBALS: &[usize] = &[20usize];
const FN_142_CALLEES: &[usize] = &[0usize, 35usize, 156usize];
const FN_143_CALLEES: &[usize] = &[0usize, 156usize];
const FN_144_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 16usize, 8usize, 1usize, 0usize, 158usize];
const FN_145_CALLEES: &[usize] = &[0usize, 12usize, 16usize, 1usize, 2usize, 8usize, 1usize, 158usize, 34usize];
const FN_146_CALLEES: &[usize] = &[0usize, 156usize, 1usize, 18usize, 16usize, 17usize, 0usize, 8usize, 0usize, 0usize, 158usize, 34usize];
const FN_147_GLOBALS: &[usize] = &[20usize];
const FN_147_CALLEES: &[usize] = &[0usize, 81usize, 71usize, 73usize, 82usize];
const FN_148_CALLEES: &[usize] = &[0usize, 49usize, 84usize];
const FN_149_CALLEES: &[usize] = &[0usize, 83usize, 71usize];
const FN_150_CALLEES: &[usize] = &[0usize, 17usize, 2usize, 16usize];
const FN_151_CALLEES: &[usize] = &[0usize, 73usize, 156usize, 16usize, 18usize, 2usize, 1usize, 8usize, 0usize, 158usize, 34usize, 1usize, 143usize, 0usize, 0usize, 149usize, 17usize, 150usize, 87usize];
const FN_152_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_152_CALLEES: &[usize] = &[0usize, 35usize, 156usize, 88usize, 71usize];
const FN_153_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_153_CALLEES: &[usize] = &[0usize, 35usize, 156usize, 88usize, 71usize];
const FN_154_CALLEES: &[usize] = &[0usize, 90usize, 50usize, 84usize, 156usize];
const FN_155_CALLEES: &[usize] = &[0usize, 88usize, 71usize];
const FN_156_CALLEES: &[usize] = &[0usize];
const FN_157_CALLEES: &[usize] = &[0usize];
const FN_158_CALLEES: &[usize] = &[0usize];
const FN_159_CALLEES: &[usize] = &[0usize];
const FN_160_CALLEES: &[usize] = &[0usize, 35usize];
const FN_161_CALLEES: &[usize] = &[0usize, 89usize];
const FN_162_CALLEES: &[usize] = &[0usize, 90usize];
const FN_163_CALLEES: &[usize] = &[0usize, 90usize];
const FN_164_CALLEES: &[usize] = &[0usize, 91usize];
const FN_165_CALLEES: &[usize] = &[0usize, 156usize];
const FN_166_CALLEES: &[usize] = &[0usize, 156usize];
const FN_167_CALLEES: &[usize] = &[0usize, 0usize];
const FN_168_CALLEES: &[usize] = &[0usize, 1usize, 156usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 156usize];
const FN_170_CALLEES: &[usize] = &[0usize, 156usize];
const FN_171_CALLEES: &[usize] = &[0usize, 54usize];
const FN_172_CALLEES: &[usize] = &[0usize];
const FN_173_GLOBALS: &[usize] = &[23usize];
const FN_173_CALLEES: &[usize] = &[0usize, 58usize, 2usize, 8usize];
const FN_174_CALLEES: &[usize] = &[0usize];
const FN_175_GLOBALS: &[usize] = &[23usize];
const FN_175_CALLEES: &[usize] = &[0usize, 60usize, 2usize, 8usize];
const FN_176_CALLEES: &[usize] = &[0usize, 53usize, 9usize, 143usize, 144usize, 1usize];
const FN_177_CALLEES: &[usize] = &[0usize, 9usize, 2usize, 151usize, 0usize, 143usize, 144usize, 53usize, 9usize, 20usize, 160usize, 152usize];
const FN_178_CALLEES: &[usize] = &[0usize, 1usize, 7usize, 0usize, 158usize];
const FN_179_CALLEES: &[usize] = &[0usize, 7usize, 9usize, 2usize, 0usize, 0usize, 158usize];
const FN_180_CALLEES: &[usize] = &[0usize, 3usize, 156usize, 19usize, 153usize, 1usize, 154usize, 155usize, 156usize, 0usize, 19usize, 17usize, 151usize, 144usize, 2usize, 52usize, 1usize];
const FN_181_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 19usize, 153usize, 156usize, 3usize, 157usize, 158usize, 155usize, 1usize, 0usize, 158usize];
const FN_182_CALLEES: &[usize] = &[0usize, 59usize, 54usize, 156usize];
const FN_183_CALLEES: &[usize] = &[0usize, 65usize, 54usize, 156usize];
const FN_184_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 19usize, 56usize, 59usize, 60usize, 158usize];
const FN_185_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 59usize, 158usize];
const FN_186_GLOBALS: &[usize] = &[8usize];
const FN_186_CALLEES: &[usize] = &[0usize, 142usize, 54usize, 55usize, 156usize, 13usize, 3usize, 12usize, 8usize, 144usize, 1usize, 20usize, 2usize, 17usize, 158usize];
const FN_187_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_188_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_189_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 54usize, 3usize, 6usize, 4usize, 19usize, 156usize, 144usize, 152usize, 2usize, 158usize];
const FN_190_CALLEES: &[usize] = &[0usize, 59usize];
const FN_191_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 1usize];
const FN_192_CALLEES: &[usize] = &[0usize, 20usize, 68usize, 0usize];
const FN_193_CALLEES: &[usize] = &[0usize, 3usize, 156usize, 20usize, 59usize, 1usize];
const FN_194_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 156usize, 7usize, 1usize, 158usize, 9usize, 2usize];
const FN_195_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 156usize, 20usize, 59usize, 13usize, 158usize, 3usize];
const FN_196_CALLEES: &[usize] = &[0usize, 1usize, 156usize, 20usize, 59usize, 60usize, 61usize, 7usize, 158usize, 143usize, 160usize, 2usize];
const FN_197_GLOBALS: &[usize] = &[8usize];
const FN_197_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 156usize, 19usize, 0usize, 17usize];
const FN_198_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 156usize, 1usize, 5usize, 69usize, 7usize, 158usize, 143usize, 160usize, 152usize, 156usize, 2usize];
const FN_199_CALLEES: &[usize] = &[0usize, 19usize, 153usize, 154usize, 155usize, 156usize];
const FN_200_CALLEES: &[usize] = &[0usize, 156usize, 6usize, 159usize, 160usize, 7usize, 19usize, 5usize, 0usize, 158usize];
const FN_201_CALLEES: &[usize] = &[0usize, 53usize];
const FN_202_CALLEES: &[usize] = &[0usize, 20usize, 156usize, 3usize];
const FN_203_CALLEES: &[usize] = &[0usize, 7usize, 156usize];
const FN_204_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 20usize, 3usize, 1usize, 158usize, 2usize, 7usize, 161usize];
const FN_205_CALLEES: &[usize] = &[0usize, 156usize, 2usize, 0usize, 1usize, 13usize, 4usize, 20usize, 158usize];
const FN_206_CALLEES: &[usize] = &[0usize, 52usize];
const FN_207_CALLEES: &[usize] = &[0usize];
const FN_208_CALLEES: &[usize] = &[0usize];
const FN_209_CALLEES: &[usize] = &[0usize];
const FN_210_CALLEES: &[usize] = &[0usize];
const FN_211_CALLEES: &[usize] = &[0usize];
const FN_212_CALLEES: &[usize] = &[0usize];
const FN_213_CALLEES: &[usize] = &[0usize, 157usize, 158usize, 154usize];
const FN_214_GLOBALS: &[usize] = &[25usize, 26usize, 27usize];
const FN_214_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 3usize];
const FN_215_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 77usize, 2usize, 3usize, 79usize, 108usize, 158usize];
const FN_216_CALLEES: &[usize] = &[0usize, 160usize, 156usize];
const FN_217_CALLEES: &[usize] = &[0usize, 156usize, 149usize];
const FN_218_CALLEES: &[usize] = &[0usize, 59usize];
const FN_219_CALLEES: &[usize] = &[0usize, 2usize, 156usize, 1usize, 20usize, 59usize];
const FN_220_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 1usize, 1usize, 8usize];
const FN_221_GLOBALS: &[usize] = &[5usize];
const FN_221_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 59usize, 1usize, 156usize, 3usize, 2usize, 7usize, 4usize, 158usize];
const FN_222_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 59usize, 1usize, 3usize, 54usize, 2usize, 7usize, 4usize, 158usize];
const FN_223_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 59usize, 1usize, 7usize, 3usize, 8usize, 156usize, 158usize];
const FN_224_CALLEES: &[usize] = &[0usize, 20usize, 1usize, 13usize, 4usize, 158usize];
const FN_225_CALLEES: &[usize] = &[0usize, 83usize, 13usize, 2usize, 1usize, 3usize, 158usize, 1usize, 7usize, 163usize, 156usize];
const FN_226_CALLEES: &[usize] = &[0usize, 104usize];
const FN_227_CALLEES: &[usize] = &[0usize];
const FN_228_GLOBALS: &[usize] = &[5usize];
const FN_228_CALLEES: &[usize] = &[0usize, 63usize, 161usize, 64usize, 156usize, 81usize];
const FN_229_CALLEES: &[usize] = &[0usize, 161usize];
const FN_230_CALLEES: &[usize] = &[0usize, 156usize, 1usize, 20usize, 59usize, 1usize, 80usize, 0usize, 0usize, 2usize];
const FN_231_CALLEES: &[usize] = &[0usize, 71usize, 156usize, 3usize, 3usize, 7usize];
const FN_232_CALLEES: &[usize] = &[0usize, 71usize, 156usize, 3usize];
const FN_233_CALLEES: &[usize] = &[0usize, 87usize, 156usize];
const FN_234_CALLEES: &[usize] = &[0usize, 87usize, 156usize];
const FN_235_CALLEES: &[usize] = &[0usize, 87usize, 156usize];
const FN_236_CALLEES: &[usize] = &[0usize, 87usize, 156usize];
const FN_237_CALLEES: &[usize] = &[0usize, 42usize, 72usize, 156usize];
const FN_238_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 72usize];
const FN_239_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 13usize, 72usize];
const FN_240_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 6usize, 72usize];
const FN_241_CALLEES: &[usize] = &[0usize, 156usize, 7usize, 71usize, 2usize, 4usize, 7usize, 15usize, 13usize];
const FN_242_CALLEES: &[usize] = &[0usize, 156usize, 7usize, 71usize, 5usize, 3usize, 7usize, 3usize, 0usize, 8usize];
const FN_243_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 156usize, 3usize, 158usize];
const FN_244_CALLEES: &[usize] = &[0usize, 156usize, 142usize, 72usize, 13usize, 4usize, 28usize, 6usize, 3usize, 27usize, 158usize, 97usize];
const FN_245_CALLEES: &[usize] = &[0usize, 156usize, 72usize, 13usize, 0usize, 3usize, 158usize, 97usize];
const FN_246_CALLEES: &[usize] = &[0usize, 7usize, 156usize, 71usize, 142usize, 9usize, 4usize, 3usize];
const FN_247_CALLEES: &[usize] = &[0usize, 84usize, 100usize];
const FN_248_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 98usize, 164usize, 82usize];
const FN_249_CALLEES: &[usize] = &[0usize, 7usize, 156usize, 71usize, 142usize, 9usize, 4usize, 13usize, 72usize, 10usize, 0usize];
const FN_250_CALLEES: &[usize] = &[0usize, 84usize, 103usize];
const FN_251_CALLEES: &[usize] = &[0usize, 87usize, 156usize, 99usize, 164usize, 0usize, 98usize, 82usize];
const FN_252_CALLEES: &[usize] = &[0usize, 156usize];
const FN_253_CALLEES: &[usize] = &[0usize];
const FN_254_CALLEES: &[usize] = &[0usize];
const FN_255_CALLEES: &[usize] = &[0usize, 63usize];
const FN_256_CALLEES: &[usize] = &[0usize, 64usize, 156usize];
const FN_257_CALLEES: &[usize] = &[0usize, 156usize, 110usize];
const FN_258_CALLEES: &[usize] = &[0usize, 156usize, 104usize];
const FN_259_CALLEES: &[usize] = &[0usize, 156usize, 7usize, 5usize, 20usize, 1usize, 158usize];
const FN_260_CALLEES: &[usize] = &[0usize, 20usize, 156usize];
const FN_261_CALLEES: &[usize] = &[0usize, 19usize, 156usize];
const FN_262_CALLEES: &[usize] = &[0usize, 13usize, 94usize, 3usize, 158usize];
const FN_263_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 162usize];
const FN_264_CALLEES: &[usize] = &[0usize, 1usize, 155usize];
const FN_265_CALLEES: &[usize] = &[0usize, 142usize];
const FN_266_CALLEES: &[usize] = &[0usize, 113usize, 13usize, 4usize, 3usize, 158usize];
const FN_267_CALLEES: &[usize] = &[0usize, 162usize];
const FN_268_CALLEES: &[usize] = &[0usize, 112usize];
const FN_269_GLOBALS: &[usize] = &[29usize, 30usize];
const FN_269_CALLEES: &[usize] = &[0usize, 5usize, 3usize];
const FN_270_CALLEES: &[usize] = &[0usize, 156usize, 142usize, 7usize, 4usize, 28usize, 4usize, 2usize, 27usize, 158usize, 1usize];
const FN_271_CALLEES: &[usize] = &[0usize, 71usize, 156usize, 5usize, 7usize, 2usize, 116usize, 5usize, 158usize, 7usize];
const FN_272_CALLEES: &[usize] = &[0usize, 71usize, 0usize];
const FN_273_CALLEES: &[usize] = &[0usize, 0usize];
const FN_274_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 3usize, 158usize];
const FN_275_CALLEES: &[usize] = &[0usize, 4usize, 20usize, 156usize, 113usize];
const FN_276_CALLEES: &[usize] = &[0usize, 4usize, 20usize, 156usize, 113usize, 13usize, 4usize, 3usize, 158usize, 1usize];
const FN_277_CALLEES: &[usize] = &[0usize, 116usize, 13usize, 4usize, 3usize, 158usize];
const FN_278_GLOBALS: &[usize] = &[24usize];
const FN_278_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 115usize];
const FN_279_GLOBALS: &[usize] = &[29usize, 30usize];
const FN_279_CALLEES: &[usize] = &[0usize, 71usize, 5usize, 3usize];
const FN_280_CALLEES: &[usize] = &[0usize, 1usize, 157usize, 158usize, 154usize];
const FN_281_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 156usize, 4usize, 4usize, 2usize, 158usize];
const FN_282_CALLEES: &[usize] = &[0usize, 114usize, 13usize, 156usize, 3usize, 162usize, 158usize];
const FN_283_CALLEES: &[usize] = &[0usize, 156usize, 122usize];
const FN_284_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 162usize];
const FN_285_CALLEES: &[usize] = &[0usize, 59usize];
const FN_286_CALLEES: &[usize] = &[0usize, 59usize];
const FN_287_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_288_CALLEES: &[usize] = &[0usize, 2usize, 7usize, 156usize];
const FN_289_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 156usize, 4usize, 4usize, 2usize, 158usize, 1usize, 154usize, 6usize, 112usize, 107usize];
const FN_290_CALLEES: &[usize] = &[0usize, 156usize, 159usize, 122usize, 0usize, 162usize, 4usize, 13usize, 3usize, 158usize];
const FN_291_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_292_GLOBALS: &[usize] = &[24usize, 32usize];
const FN_292_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 5usize];
const FN_293_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_294_CALLEES: &[usize] = &[0usize, 3usize, 73usize];
const FN_295_GLOBALS: &[usize] = &[24usize];
const FN_295_CALLEES: &[usize] = &[0usize, 59usize, 76usize];
const FN_296_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 162usize, 159usize, 122usize, 71usize, 115usize];
const FN_297_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 131usize];
const FN_298_CALLEES: &[usize] = &[0usize, 127usize, 156usize, 0usize, 59usize];
const FN_299_GLOBALS: &[usize] = &[24usize];
const FN_299_CALLEES: &[usize] = &[0usize, 59usize];
const FN_300_GLOBALS: &[usize] = &[24usize];
const FN_300_CALLEES: &[usize] = &[0usize, 59usize, 0usize, 156usize, 0usize, 2usize, 162usize];
const FN_301_CALLEES: &[usize] = &[0usize, 3usize, 74usize];
const FN_302_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_303_GLOBALS: &[usize] = &[24usize];
const FN_303_CALLEES: &[usize] = &[0usize, 59usize, 75usize];
const FN_304_GLOBALS: &[usize] = &[24usize];
const FN_304_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 2usize, 0usize, 105usize, 61usize, 106usize];
const FN_305_CALLEES: &[usize] = &[0usize, 6usize, 156usize, 165usize];
const FN_306_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_307_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_308_CALLEES: &[usize] = &[0usize, 4usize, 156usize, 162usize, 7usize, 71usize, 4usize, 2usize, 4usize, 2usize, 158usize];
const FN_309_CALLEES: &[usize] = &[0usize, 13usize, 59usize, 156usize, 3usize, 158usize];
const FN_310_GLOBALS: &[usize] = &[24usize];
const FN_310_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 122usize, 159usize, 61usize, 13usize, 3usize, 158usize];
const FN_311_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_312_GLOBALS: &[usize] = &[28usize];
const FN_312_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 3usize, 158usize];
const FN_313_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 156usize, 162usize, 3usize, 158usize];
const FN_314_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 162usize];
const FN_315_CALLEES: &[usize] = &[0usize, 20usize, 156usize, 111usize];
const FN_316_CALLEES: &[usize] = &[0usize, 20usize, 156usize, 13usize, 4usize, 3usize, 158usize, 1usize];
const FN_317_CALLEES: &[usize] = &[0usize, 137usize, 3usize, 2usize, 156usize, 63usize, 86usize, 165usize, 122usize, 64usize, 124usize, 0usize];
const FN_318_CALLEES: &[usize] = &[0usize, 156usize, 120usize, 0usize, 162usize, 122usize, 71usize];
const FN_319_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 3usize, 72usize, 162usize, 158usize, 120usize, 0usize, 4usize, 122usize];
const FN_320_GLOBALS: &[usize] = &[24usize];
const FN_320_CALLEES: &[usize] = &[0usize, 119usize, 156usize, 13usize, 0usize, 59usize, 3usize, 118usize, 71usize, 113usize, 121usize, 154usize, 4usize, 0usize, 3usize, 7usize, 4usize, 1usize, 158usize];
const FN_321_CALLEES: &[usize] = &[0usize, 121usize, 155usize, 156usize, 2usize];
const FN_322_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 3usize, 4usize, 158usize, 120usize, 0usize, 162usize, 159usize, 122usize, 71usize];
const FN_323_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 3usize, 1usize, 4usize, 158usize, 120usize, 0usize, 162usize, 122usize, 71usize, 159usize, 14usize];
const FN_324_CALLEES: &[usize] = &[0usize, 156usize, 72usize, 0usize];
const FN_325_CALLEES: &[usize] = &[0usize, 0usize, 156usize];
const FN_326_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 13usize, 72usize, 3usize, 158usize];
const FN_327_CALLEES: &[usize] = &[0usize, 115usize, 121usize, 154usize, 156usize, 0usize, 162usize, 72usize, 0usize, 0usize];
const FN_328_CALLEES: &[usize] = &[0usize, 162usize, 156usize, 71usize, 13usize, 3usize, 21usize, 72usize, 2usize, 113usize, 114usize, 3usize, 2usize];
const FN_329_GLOBALS: &[usize] = &[28usize];
const FN_329_CALLEES: &[usize] = &[0usize, 13usize, 71usize, 3usize, 156usize, 21usize, 72usize, 2usize, 113usize, 114usize, 3usize, 2usize];
const FN_330_CALLEES: &[usize] = &[0usize, 156usize, 3usize, 124usize, 71usize, 115usize, 121usize, 154usize, 140usize, 2usize, 135usize, 127usize, 0usize, 59usize];
const FN_331_CALLEES: &[usize] = &[0usize, 71usize, 113usize, 156usize, 114usize, 3usize, 124usize, 115usize, 15usize, 154usize];
const FN_332_CALLEES: &[usize] = &[0usize, 156usize, 6usize];
const FN_333_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 7usize];
const FN_334_GLOBALS: &[usize] = &[24usize, 34usize, 29usize];
const FN_334_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 0usize, 59usize, 3usize, 73usize, 71usize, 0usize, 154usize, 4usize, 61usize, 74usize, 115usize, 1usize, 5usize, 2usize, 158usize];
const FN_335_CALLEES: &[usize] = &[0usize, 147usize, 156usize, 0usize];
const FN_336_CALLEES: &[usize] = &[0usize, 10usize, 149usize];
const FN_337_GLOBALS: &[usize] = &[24usize, 34usize, 29usize];
const FN_337_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 73usize, 61usize, 74usize, 71usize, 115usize, 5usize, 2usize];
const FN_338_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 3usize, 72usize, 162usize, 158usize, 137usize, 63usize, 86usize, 165usize, 122usize, 6usize, 64usize, 159usize, 70usize];
const FN_339_CALLEES: &[usize] = &[0usize, 155usize, 156usize, 64usize, 122usize];
const FN_340_CALLEES: &[usize] = &[0usize, 130usize, 149usize];
const FN_341_CALLEES: &[usize] = &[0usize, 9usize, 149usize];
const FN_342_CALLEES: &[usize] = &[0usize, 86usize, 156usize, 165usize, 122usize, 6usize, 64usize, 159usize, 70usize];
const FN_343_CALLEES: &[usize] = &[0usize, 156usize, 64usize, 122usize];
const FN_344_CALLEES: &[usize] = &[0usize, 156usize, 102usize, 63usize, 72usize, 13usize, 3usize, 162usize, 158usize, 7usize, 5usize, 130usize];
const FN_345_CALLEES: &[usize] = &[0usize, 138usize, 127usize, 156usize, 63usize, 9usize];
const FN_346_CALLEES: &[usize] = &[0usize, 156usize, 72usize, 0usize, 71usize, 115usize, 122usize, 154usize, 144usize, 120usize];
const FN_347_CALLEES: &[usize] = &[0usize, 156usize, 3usize, 71usize, 115usize, 122usize, 154usize, 144usize, 120usize];
const FN_348_CALLEES: &[usize] = &[0usize, 72usize, 156usize, 3usize, 71usize, 115usize, 122usize, 154usize, 121usize, 112usize];
const FN_349_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 71usize, 115usize, 11usize];
const FN_350_GLOBALS: &[usize] = &[24usize];
const FN_350_CALLEES: &[usize] = &[0usize, 119usize, 156usize, 13usize, 0usize, 59usize, 3usize, 118usize, 71usize, 113usize, 2usize, 154usize, 11usize, 4usize, 158usize];
const FN_351_GLOBALS: &[usize] = &[24usize];
const FN_351_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 0usize, 59usize, 3usize, 61usize, 158usize];
const FN_352_CALLEES: &[usize] = &[0usize, 71usize, 113usize, 156usize, 121usize, 155usize, 0usize, 59usize, 134usize, 129usize, 142usize, 143usize, 114usize, 13usize, 154usize, 14usize];
const FN_353_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_354_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_355_GLOBALS: &[usize] = &[24usize];
const FN_355_CALLEES: &[usize] = &[0usize, 0usize, 156usize, 0usize, 61usize, 59usize, 0usize];
const FN_356_CALLEES: &[usize] = &[0usize, 0usize, 156usize, 0usize];
const FN_357_CALLEES: &[usize] = &[0usize, 71usize, 113usize, 75usize, 156usize, 121usize, 155usize, 129usize, 142usize, 143usize, 130usize, 114usize, 2usize];
const FN_358_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 0usize, 71usize, 142usize, 3usize, 158usize];
const FN_359_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 3usize, 124usize, 71usize, 115usize, 122usize, 154usize, 0usize, 142usize, 3usize, 158usize];
const FN_360_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 123usize, 115usize, 114usize, 72usize, 0usize, 71usize, 122usize, 154usize, 0usize, 162usize, 124usize, 142usize, 3usize, 158usize];
const FN_361_CALLEES: &[usize] = &[0usize, 128usize, 154usize, 156usize, 155usize, 141usize, 64usize, 122usize, 138usize, 2usize, 135usize, 134usize, 136usize, 0usize, 162usize, 6usize];
const FN_362_CALLEES: &[usize] = &[0usize, 113usize, 156usize, 122usize, 126usize, 148usize, 155usize, 114usize, 15usize, 0usize];
const FN_363_CALLEES: &[usize] = &[0usize, 113usize, 156usize, 122usize, 121usize, 154usize, 155usize, 0usize, 59usize, 114usize, 159usize, 126usize, 148usize, 2usize, 15usize, 0usize];
const FN_364_CALLEES: &[usize] = &[0usize, 2usize, 156usize, 122usize, 0usize, 4usize, 159usize, 162usize, 118usize, 71usize, 122usize, 154usize, 129usize, 11usize, 121usize, 59usize, 134usize, 119usize, 2usize];
const FN_365_CALLEES: &[usize] = &[0usize, 127usize, 156usize, 159usize, 122usize, 0usize, 162usize, 71usize, 2usize, 4usize, 13usize, 3usize, 7usize, 4usize, 158usize, 12usize, 138usize];
const FN_366_GLOBALS: &[usize] = &[26usize, 27usize];
const FN_366_CALLEES: &[usize] = &[0usize, 156usize, 3usize, 5usize, 142usize, 0usize];
const FN_367_CALLEES: &[usize] = &[0usize, 1usize, 154usize];
const FN_368_CALLEES: &[usize] = &[0usize, 72usize, 156usize, 3usize, 71usize, 115usize, 122usize, 154usize, 144usize, 151usize];
const FN_369_GLOBALS: &[usize] = &[25usize];
const FN_369_CALLEES: &[usize] = &[0usize, 71usize, 3usize, 156usize, 5usize, 150usize, 0usize, 115usize, 1usize, 135usize];
const FN_370_CALLEES: &[usize] = &[0usize, 72usize, 13usize, 156usize, 3usize, 162usize, 4usize, 158usize];
const FN_371_CALLEES: &[usize] = &[0usize, 115usize, 156usize, 159usize, 122usize, 146usize, 20usize, 4usize, 142usize];
const FN_372_CALLEES: &[usize] = &[0usize, 156usize];
const FN_373_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 3usize, 1usize, 158usize];
const FN_374_CALLEES: &[usize] = &[0usize, 0usize, 20usize, 156usize, 142usize];
const FN_375_CALLEES: &[usize] = &[0usize, 0usize, 20usize, 156usize, 142usize, 13usize, 4usize, 3usize, 158usize, 1usize];
const FN_376_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_377_CALLEES: &[usize] = &[0usize, 156usize, 4usize, 12usize];
const FN_378_CALLEES: &[usize] = &[0usize, 72usize, 3usize, 156usize, 124usize, 71usize, 115usize, 1usize, 0usize, 154usize];
const FN_379_GLOBALS: &[usize] = &[25usize, 26usize, 27usize];
const FN_379_CALLEES: &[usize] = &[0usize, 71usize, 3usize, 5usize, 156usize, 140usize, 125usize, 77usize, 2usize, 72usize, 4usize, 0usize, 113usize, 141usize];
const FN_380_GLOBALS: &[usize] = &[25usize];
const FN_380_CALLEES: &[usize] = &[0usize, 2usize, 2usize, 156usize, 0usize, 162usize, 71usize, 4usize, 4usize, 13usize, 3usize, 7usize, 4usize, 158usize, 12usize, 59usize, 0usize, 114usize, 154usize, 12usize];
const FN_381_CALLEES: &[usize] = &[0usize, 122usize, 156usize, 155usize, 152usize, 13usize, 0usize, 154usize, 4usize, 158usize];
const FN_382_CALLEES: &[usize] = &[0usize, 108usize, 153usize, 107usize];
const FN_383_CALLEES: &[usize] = &[0usize, 110usize, 154usize, 109usize, 156usize];
const FN_384_CALLEES: &[usize] = &[156usize];
const FN_406_CALLEES: &[usize] = &[156usize];
const FN_407_CALLEES: &[usize] = &[156usize];
const FN_410_CALLEES: &[usize] = &[156usize];
const FN_413_CALLEES: &[usize] = &[148usize];
const FN_415_CALLEES: &[usize] = &[156usize];
const FN_418_CALLEES: &[usize] = &[156usize];
const FN_427_CALLEES: &[usize] = &[156usize];
const FN_428_CALLEES: &[usize] = &[156usize];
const FN_431_CALLEES: &[usize] = &[156usize];
const FN_433_CALLEES: &[usize] = &[156usize];
const FN_434_CALLEES: &[usize] = &[156usize];
const FN_436_CALLEES: &[usize] = &[156usize];
const FN_437_CALLEES: &[usize] = &[156usize];
const FN_438_CALLEES: &[usize] = &[162usize];
const FN_440_CALLEES: &[usize] = &[161usize];
const FN_441_CALLEES: &[usize] = &[156usize];
const FN_443_CALLEES: &[usize] = &[156usize];
const FN_447_CALLEES: &[usize] = &[0usize, 156usize, 155usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b817d5743d83, step: None, globals: &[], callees: FN_323_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_91042a9fd245, step: None, globals: &[], callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_435afa3fa411, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_435afa3fa411_step), globals: &[], callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_9bdb6ea79e7a, step: None, globals: &[], callees: FN_360_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_d517268cb3f2, step: None, globals: &[], callees: FN_378_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_991075b9937e, step: None, globals: &[], callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_59871c6cc259, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_59871c6cc259_step), globals: &[], callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_269ed3315896, step: None, globals: &[], callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5b6ec500f6f8, step: None, globals: &[], callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_0ac5780a4512, step: None, globals: &[], callees: FN_375_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_dcfb91efad95, step: None, globals: &[], callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_90e532a43c49, step: Some(ctb_wasm_sub_85899_99792_5::ChunkFns::f_90e532a43c49_step), globals: &[], callees: FN_363_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da2266d64bd1, step: None, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_7b0537c5e408, step: None, globals: &[], callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_0e7a1d152b01, step: None, globals: FN_320_GLOBALS, callees: FN_320_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_da7c25e54a34, step: None, globals: &[], callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0f40f7ed4a49, step: None, globals: &[], callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_0797209896bd, step: None, globals: &[], callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5854868cae17, step: None, globals: &[], callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_7c8534d6ce9f, step: Some(ctb_wasm_sub_85900_04292::ChunkFns::f_7c8534d6ce9f_step), globals: &[], callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_3da758d6a373, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_3da758d6a373_step), globals: &[], callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_ce275cd22a80, step: None, globals: &[], callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_a62a7501dc4c, step: None, globals: &[], callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_bff74eab5e9d, step: None, globals: FN_350_GLOBALS, callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_99b30a2f8023, step: None, globals: FN_351_GLOBALS, callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_7b5065e5ca9e, step: None, globals: &[], callees: FN_361_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_b91d5387f1ea, step: None, globals: FN_334_GLOBALS, callees: FN_334_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_b74a6895c4be, step: None, globals: FN_379_GLOBALS, callees: FN_379_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_5c635410bddb, step: None, globals: &[], callees: FN_381_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a7e73fa05f05, step: None, globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5c06f1814f81, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8ba6a77ef47c, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94_step), globals: FN_87_GLOBALS, callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5b9a8ea9dc49, step: None, globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_90_GLOBALS, callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_91_GLOBALS, callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4f67b78c75ce, step: None, globals: FN_92_GLOBALS, callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_59e94571c701, step: None, globals: FN_93_GLOBALS, callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7b2c35be9d49, step: None, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_74a9fa2bfe0a, step: None, globals: FN_99_GLOBALS, callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4fbf59feb15f, step: None, globals: FN_100_GLOBALS, callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd26bdb27e07, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2e4d9f5b106a, step: None, globals: FN_116_GLOBALS, callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705_step), globals: &[], callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_98dff3b8d075, step: None, globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6d4f85b73052, step: None, globals: &[], callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b877ff870bd7, step: None, globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c98619de64a4, step: None, globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_194959f8417c, step: None, globals: &[], callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_932fef2939d1, step: None, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_09800fe9ca29, step: None, globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5_step), globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67_step), globals: &[], callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b_step), globals: FN_147_GLOBALS, callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388_step), globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f_step), globals: &[], callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3d62550f8c7b, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_7b2673a6e437, step: None, globals: &[], callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_177e46f9a897, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9aaed9dd0ad1, step: None, globals: FN_153_GLOBALS, callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8f8506d6df3c, step: None, globals: &[], callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50_step), globals: &[], callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4d14c603695c, step: None, globals: &[], callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a_step), globals: &[], callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d1b11ed3f241, step: None, globals: &[], callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_8950e55cf334, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_04b5dc12a38b, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_dbf6166cb0a4, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_aec8a7332769, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2e367e131bdc, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_12070b02595d, step: None, globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2ffc4f64548a, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_fdd54a07dc94, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_cd08df52955e, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_d9a21be549c4, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_d9a21be549c4_step), globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_9f4c4c0374ea, step: None, globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_6bc112fd1abb, step: None, globals: &[], callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2daa493a7686, step: None, globals: &[], callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b52072b004d7, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_b52072b004d7_step), globals: &[], callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b96fbe172a93, step: None, globals: &[], callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_e4005556be57, step: None, globals: &[], callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5ce2792a1f1f, step: None, globals: FN_329_GLOBALS, callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_c16f79ef7d64, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_c16f79ef7d64_step), globals: &[], callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_d3f25ae6c9ba, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_d3f25ae6c9ba_step), globals: &[], callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_046c7d06473a, step: None, globals: &[], callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_08eeae167496, step: Some(ctb_wasm_sub_85899_99792_5::ChunkFns::f_08eeae167496_step), globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_332ff1f852b1, step: None, globals: &[], callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_2bee69eae73b, step: None, globals: &[], callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_24f235dea10b, step: None, globals: &[], callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_8deab181b043, step: None, globals: &[], callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_bfe5de2566e2, step: None, globals: &[], callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_dfff0766e49b, step: None, globals: &[], callees: FN_368_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6aaeb26bd959, step: None, globals: FN_369_GLOBALS, callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_1cdb84a44567, step: None, globals: &[], callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_991400c9c88c, step: None, globals: &[], callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_9817a965a0ec, step: None, globals: &[], callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_63ba69e7ea54, step: None, globals: &[], callees: FN_374_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_0458d7b64eaa, step: None, globals: &[], callees: FN_377_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_413_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6b201c7793d9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0135d9aa351d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_05275c674cef, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_17e7d6020573, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ea9d9ce995ad, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d173a6c779a9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_21fc3127218b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_364f639db195, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_434_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_438_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_440_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_443_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3703e1ea6014, step: None, globals: &[], callees: FN_42_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_069bfa53719d, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_410_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_418_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_428_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_431_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_436_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_7c382c975385, step: None, globals: &[], callees: FN_316_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_a9b354a3b929, step: Some(ctb_wasm_sub_85900_04292::ChunkFns::f_a9b354a3b929_step), globals: FN_300_GLOBALS, callees: FN_300_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_bf8c929a0c0b, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_9213231b1a98, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_55ae44798bb7, step: None, globals: &[], callees: FN_315_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_be535a04e70d, step: None, globals: &[], callees: FN_311_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_7bf55ae11c57, step: None, globals: &[], callees: FN_353_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_63d5328cb85d, step: None, globals: &[], callees: FN_354_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_23dba6d7dd06, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f681612d625d, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_1db5af19703a, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_e3c5746bce6c, step: None, globals: FN_355_GLOBALS, callees: FN_355_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ca2f44c9c36d, step: None, globals: &[], callees: FN_356_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_406_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_433_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_437_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b7aa7a0cf1a, step: None, globals: &[], callees: FN_199_CALLEES },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8d2498732f32, step: None, globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a_step), globals: &[], callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_6b0b72a523bd, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_e9d910f2850b, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_af70e6f6b98e, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2bd2a6484e4c, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f05c740771f1, step: None, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_686b6e76d75b, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_2e082b220194, step: None, globals: &[], callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_779cd80c722b, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6a5b733dfe02, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_1520f078f33c, step: None, globals: &[], callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_2dbdaa9f22ef, step: None, globals: &[], callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_226d7b6fab88, step: None, globals: FN_310_GLOBALS, callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_63d63a138a99, step: None, globals: &[], callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_ed0cd21837b5, step: None, globals: &[], callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_415_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_051d0f6d698c, step: None, globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_d34b5319eb40, step: None, globals: &[], callees: FN_287_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_91724bba92b0, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8784b6b05afe, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3de003086be6, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ad3879a41b90, step: None, globals: FN_68_GLOBALS, callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ba147d615bd8, step: None, globals: FN_69_GLOBALS, callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_70_GLOBALS, callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_71_GLOBALS, callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_72_GLOBALS, callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074_step), globals: FN_82_GLOBALS, callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8_step), globals: FN_83_GLOBALS, callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5d1809e7ac76, step: None, globals: FN_84_GLOBALS, callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5065397f1541, step: None, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3739361f4d86, step: None, globals: &[], callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8450c6613461, step: None, globals: &[], callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d665406e3926, step: None, globals: &[], callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bb49ba0df57a, step: None, globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8_step), globals: &[], callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab_step), globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64_step), globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e8d866d5258f, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_425cd097561c, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7_step), globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1_step), globals: FN_130_GLOBALS, callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_131_GLOBALS, callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_132_GLOBALS, callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c36970612d37, step: None, globals: FN_142_GLOBALS, callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0ad35ae415c3, step: None, globals: &[], callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e35c60480e6f, step: None, globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311_step), globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0f10e0a30bb9, step: None, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae102363b7e9, step: None, globals: FN_173_GLOBALS, callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_57f7b3f30fad, step: None, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_917f968a4d01, step: None, globals: FN_175_GLOBALS, callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_afc9c260653b, step: None, globals: &[], callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ecbcd2f7b6b1, step: None, globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f951fcb23ee0, step: None, globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_fb3aea01b1b3, step: None, globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4c16c9740699, step: None, globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_01311bf54532, step: None, globals: &[], callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_75975c09d77c, step: None, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_353248f84b3c, step: None, globals: FN_197_GLOBALS, callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_97575159cb9b, step: None, globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_ef343691739d, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_015f9073be43, step: None, globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_a70e338d47a6, step: None, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4d70bf5b84f6, step: None, globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_2c4dd4deba78, step: None, globals: FN_214_GLOBALS, callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_a633aa78ba0f, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5c11e72c9404, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_893b80a6c42d, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4526cf51de46, step: None, globals: FN_221_GLOBALS, callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_6b05a37ac1fc, step: None, globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f70fe3715667, step: None, globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4c7e2ea3afe7, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_4c7e2ea3afe7_step), globals: FN_228_GLOBALS, callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_c675129cb49a, step: None, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2cbd5487bc41, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_d80fdede095e, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_d80fdede095e_step), globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_277cb44041a6, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_946613f73e82, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b9ce76c70f81, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_78b7f76e460f, step: None, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_14486b61afd1, step: None, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_624323577f60, step: None, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_69a671db8554, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0183d77b7d63, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0183d77b7d63_step), globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6d0e7c9d7845, step: None, globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0a9a4785c60a, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0a9a4785c60a_step), globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ef8b50543f8d, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_ef8b50543f8d_step), globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5d83dd576e51, step: None, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_674b7c311096, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_674b7c311096_step), globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_39e42491238e, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_32eeb58b33eb, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_32eeb58b33eb_step), globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_ff549a208b37, step: None, globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_47accd0da995, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4907ab3a3b02, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_4907ab3a3b02_step), globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4907ab3a3b02, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_4907ab3a3b02_step), globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6475fa024a46, step: None, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_13380c453510, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_68399f191b75, step: None, globals: FN_269_GLOBALS, callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_b929a22c04da, step: None, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_82f74da807e0, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_82f74da807e0_step), globals: &[], callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_39a5a4c96503, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_39a5a4c96503_step), globals: FN_278_GLOBALS, callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_b79fbdbb0255, step: None, globals: FN_279_GLOBALS, callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_aad5346ca32a, step: None, globals: &[], callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_c5cf3b94cb66, step: None, globals: &[], callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7db34f0f0aaa, step: None, globals: &[], callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_13f1e942dbfa, step: None, globals: &[], callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_52638b574c01, step: None, globals: &[], callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b7ba489a6aae, step: None, globals: &[], callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_8f78088c7159, step: None, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4f7eecfe58d8, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_ebe895c80e09, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_a6b6e44380da, step: None, globals: &[], callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_98d4f7574afc, step: None, globals: FN_292_GLOBALS, callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_2e3c70c83131, step: None, globals: &[], callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d_step), globals: &[], callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db_step), globals: FN_295_GLOBALS, callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_898733027aaf, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_898733027aaf_step), globals: &[], callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_49acadc9945d, step: None, globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_bbddbcb13af0, step: None, globals: FN_299_GLOBALS, callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d_step), globals: &[], callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_d7254f2bac24, step: None, globals: &[], callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db_step), globals: FN_303_GLOBALS, callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_beec86d9526c, step: None, globals: FN_304_GLOBALS, callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_766c7cced40b, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_9d4377adb44a, step: None, globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5030769180d2, step: None, globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_754b80282c2c, step: None, globals: &[], callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_ab09ab8e028e, step: None, globals: &[], callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_406a367d13af, step: None, globals: &[], callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_30ba28b0780c, step: None, globals: FN_337_GLOBALS, callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_41a17872f38f, step: None, globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_da4d734404c1, step: None, globals: &[], callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_b1fe8061a79c, step: None, globals: FN_366_GLOBALS, callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_a22b85ae0512, step: None, globals: &[], callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_6514e37d666d, step: None, globals: &[], callees: FN_376_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_d4ddfac045bd, step: None, globals: FN_380_GLOBALS, callees: FN_380_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_76a9d0cc32a1, step: Some(ctb_wasm_sub_85900_04292::ChunkFns::f_76a9d0cc32a1_step), globals: &[], callees: FN_382_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_774b4930254a, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_774b4930254a_step), globals: &[], callees: FN_383_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_441_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_8e3732c17bba, step: None, globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_56e04e8bb4be, step: None, globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_2db8e1ab4828, step: None, globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_165_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e02f22d19586, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_edef68562519, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1cb2594471c2, step: None, globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7_step), globals: &[], callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9_step), globals: &[], callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_384_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_407_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_427_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_ddef7396f086, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_ef50be3052ea, step: None, globals: FN_312_GLOBALS, callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_8d196c50ff40, step: None, globals: &[], callees: FN_373_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_447_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85900_04292::ChunkFns::f_2598b6553aa7, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i64_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I64_RET_I32,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i64_ret_i32: BOUND_SIG_P_I32_I32_I64_RET_I32,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i64_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_RET_I64,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I64_I32_RET_I64,
    sig_p_i32_i64_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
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
    (2228243u128, [0xcd, 0xf8, 0xd4, 0xa7, 0xf9, 0xc9, 0x04, 0xbd, 0x5f, 0x02, 0x50, 0x34, 0x97, 0x26, 0x4a, 0x2e, 0x2c, 0xda, 0xa2, 0x33, 0xd2, 0x17, 0x83, 0x12, 0x0f, 0x69, 0x48, 0x78, 0xe3, 0x91, 0x76, 0x9e]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85900_04292/f19@l8590029592",
    accounting_version: 2u32,
    wasm_sha256: [0x58, 0x4d, 0xd1, 0x6c, 0xff, 0x4c, 0x23, 0x7d, 0x81, 0xb5, 0x44, 0x7b, 0x0b, 0x36, 0x9b, 0x61, 0xe1, 0x14, 0x34, 0x6f, 0xb5, 0x62, 0xa4, 0x28, 0x33, 0x85, 0x4d, 0x79, 0xb5, 0x22, 0xe5, 0x9a],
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
    let g37: i32 = 256i32;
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
    vm.heap_ptr = g37;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24, g25, g26, g27, g28, g29, g30, g31, g32, g33, g34, g35, g36];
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

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize, 32usize, 33usize, 34usize, 35usize, 36usize];
const FN_0_CALLEES: &[usize] = &[156usize];
const FN_1_CALLEES: &[usize] = &[0usize, 156usize];
const FN_2_CALLEES: &[usize] = &[0usize, 156usize];
const FN_3_CALLEES: &[usize] = &[0usize, 156usize];
const FN_4_CALLEES: &[usize] = &[0usize, 156usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 156usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 8usize, 156usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 9usize, 156usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 156usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 10usize, 156usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 156usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 5usize, 156usize];
const FN_12_CALLEES: &[usize] = &[0usize, 142usize];
const FN_13_CALLEES: &[usize] = &[0usize, 142usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 156usize];
const FN_19_CALLEES: &[usize] = &[0usize, 156usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 156usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 156usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 142usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 156usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 156usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 156usize];
const FN_29_CALLEES: &[usize] = &[0usize, 156usize];
const FN_30_CALLEES: &[usize] = &[0usize, 156usize];
const FN_31_CALLEES: &[usize] = &[0usize, 156usize];
const FN_32_CALLEES: &[usize] = &[0usize, 156usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 143usize, 0usize, 156usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 143usize, 1usize, 156usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 156usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 156usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 143usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 143usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 144usize];
const FN_40_CALLEES: &[usize] = &[0usize, 144usize];
const FN_41_CALLEES: &[usize] = &[0usize, 144usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 143usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 156usize, 143usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 142usize, 156usize, 2usize, 157usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 145usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 156usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 156usize];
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
const FN_57_CALLEES: &[usize] = &[0usize, 156usize];
const FN_58_CALLEES: &[usize] = &[0usize, 156usize];
const FN_59_CALLEES: &[usize] = &[0usize, 0usize];
const FN_60_CALLEES: &[usize] = &[0usize];
const FN_61_CALLEES: &[usize] = &[0usize, 156usize];
const FN_62_CALLEES: &[usize] = &[0usize, 2usize];
const FN_63_CALLEES: &[usize] = &[0usize, 156usize];
const FN_64_CALLEES: &[usize] = &[0usize, 156usize];
const FN_65_CALLEES: &[usize] = &[0usize, 156usize];
const FN_66_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_66_CALLEES: &[usize] = &[0usize, 12usize, 156usize];
const FN_67_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_67_CALLEES: &[usize] = &[0usize, 14usize, 156usize, 13usize];
const FN_68_GLOBALS: &[usize] = &[1usize];
const FN_68_CALLEES: &[usize] = &[0usize, 156usize];
const FN_69_GLOBALS: &[usize] = &[1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 20usize, 156usize, 11usize];
const FN_70_GLOBALS: &[usize] = &[1usize];
const FN_70_CALLEES: &[usize] = &[0usize, 156usize];
const FN_71_GLOBALS: &[usize] = &[1usize];
const FN_71_CALLEES: &[usize] = &[0usize, 8usize, 156usize];
const FN_72_GLOBALS: &[usize] = &[1usize];
const FN_72_CALLEES: &[usize] = &[0usize, 9usize, 156usize];
const FN_73_CALLEES: &[usize] = &[0usize, 146usize];
const FN_74_CALLEES: &[usize] = &[0usize, 146usize];
const FN_75_CALLEES: &[usize] = &[0usize];
const FN_76_CALLEES: &[usize] = &[0usize, 40usize];
const FN_77_CALLEES: &[usize] = &[0usize, 40usize];
const FN_78_CALLEES: &[usize] = &[0usize, 40usize];
const FN_79_CALLEES: &[usize] = &[0usize, 13usize, 6usize, 12usize];
const FN_80_CALLEES: &[usize] = &[0usize, 13usize, 7usize, 12usize];
const FN_81_CALLEES: &[usize] = &[0usize, 13usize, 8usize, 12usize];
const FN_82_GLOBALS: &[usize] = &[15usize];
const FN_82_CALLEES: &[usize] = &[0usize, 45usize];
const FN_83_GLOBALS: &[usize] = &[8usize];
const FN_83_CALLEES: &[usize] = &[0usize, 14usize, 13usize, 7usize];
const FN_84_GLOBALS: &[usize] = &[18usize, 15usize, 1usize];
const FN_84_CALLEES: &[usize] = &[0usize, 146usize, 156usize, 25usize];
const FN_85_CALLEES: &[usize] = &[0usize, 44usize];
const FN_86_CALLEES: &[usize] = &[0usize, 45usize];
const FN_87_GLOBALS: &[usize] = &[15usize];
const FN_87_CALLEES: &[usize] = &[0usize, 146usize, 26usize, 11usize, 8usize, 14usize, 0usize, 3usize];
const FN_88_GLOBALS: &[usize] = &[15usize, 18usize, 17usize];
const FN_88_CALLEES: &[usize] = &[0usize, 146usize];
const FN_89_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_89_CALLEES: &[usize] = &[0usize, 47usize, 44usize, 156usize];
const FN_90_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_90_CALLEES: &[usize] = &[0usize, 48usize, 45usize, 156usize];
const FN_91_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_91_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 156usize];
const FN_92_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize, 1usize];
const FN_92_CALLEES: &[usize] = &[0usize, 146usize, 156usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_93_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize];
const FN_93_CALLEES: &[usize] = &[0usize, 146usize, 156usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_94_CALLEES: &[usize] = &[0usize, 55usize, 14usize, 156usize, 44usize, 45usize];
const FN_95_CALLEES: &[usize] = &[0usize, 156usize];
const FN_96_CALLEES: &[usize] = &[0usize, 156usize];
const FN_97_CALLEES: &[usize] = &[0usize, 156usize];
const FN_98_CALLEES: &[usize] = &[0usize, 156usize];
const FN_99_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_99_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 19usize, 12usize];
const FN_100_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_100_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 143usize, 1usize, 2usize];
const FN_101_CALLEES: &[usize] = &[0usize, 13usize, 9usize];
const FN_102_CALLEES: &[usize] = &[0usize, 13usize, 10usize];
const FN_103_CALLEES: &[usize] = &[0usize, 13usize, 11usize];
const FN_104_GLOBALS: &[usize] = &[18usize];
const FN_104_CALLEES: &[usize] = &[0usize, 146usize];
const FN_105_CALLEES: &[usize] = &[0usize, 27usize];
const FN_106_CALLEES: &[usize] = &[0usize, 51usize];
const FN_107_CALLEES: &[usize] = &[0usize, 52usize];
const FN_108_CALLEES: &[usize] = &[0usize, 53usize];
const FN_109_CALLEES: &[usize] = &[0usize, 54usize];
const FN_110_CALLEES: &[usize] = &[0usize, 50usize, 55usize];
const FN_111_CALLEES: &[usize] = &[0usize, 55usize];
const FN_112_CALLEES: &[usize] = &[0usize, 56usize];
const FN_113_CALLEES: &[usize] = &[0usize, 60usize];
const FN_114_CALLEES: &[usize] = &[0usize, 61usize];
const FN_115_CALLEES: &[usize] = &[0usize, 2usize, 16usize, 5usize];
const FN_116_GLOBALS: &[usize] = &[20usize];
const FN_116_CALLEES: &[usize] = &[0usize, 34usize, 156usize];
const FN_117_CALLEES: &[usize] = &[0usize];
const FN_118_GLOBALS: &[usize] = &[20usize];
const FN_118_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 156usize];
const FN_119_GLOBALS: &[usize] = &[20usize];
const FN_119_CALLEES: &[usize] = &[0usize, 156usize];
const FN_120_CALLEES: &[usize] = &[0usize, 36usize];
const FN_121_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 156usize, 71usize];
const FN_122_CALLEES: &[usize] = &[0usize, 26usize, 38usize, 14usize, 71usize];
const FN_123_CALLEES: &[usize] = &[0usize, 4usize, 71usize, 1usize];
const FN_124_CALLEES: &[usize] = &[0usize, 5usize];
const FN_125_GLOBALS: &[usize] = &[8usize];
const FN_125_CALLEES: &[usize] = &[0usize, 156usize, 16usize, 1usize, 0usize];
const FN_126_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 156usize, 41usize];
const FN_127_GLOBALS: &[usize] = &[15usize, 1usize, 18usize];
const FN_127_CALLEES: &[usize] = &[0usize, 41usize, 156usize, 0usize, 142usize, 18usize, 27usize];
const FN_128_GLOBALS: &[usize] = &[1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 42usize, 156usize, 2usize];
const FN_129_GLOBALS: &[usize] = &[1usize];
const FN_129_CALLEES: &[usize] = &[0usize, 42usize, 156usize, 3usize];
const FN_130_GLOBALS: &[usize] = &[1usize];
const FN_130_CALLEES: &[usize] = &[0usize, 42usize, 156usize, 4usize];
const FN_131_GLOBALS: &[usize] = &[1usize];
const FN_131_CALLEES: &[usize] = &[0usize, 43usize, 156usize, 20usize];
const FN_132_GLOBALS: &[usize] = &[1usize];
const FN_132_CALLEES: &[usize] = &[0usize, 43usize, 156usize, 21usize];
const FN_133_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 17usize, 1usize, 8usize, 0usize, 0usize, 1usize, 158usize, 71usize];
const FN_134_CALLEES: &[usize] = &[0usize, 2usize, 16usize];
const FN_135_CALLEES: &[usize] = &[0usize, 73usize, 159usize];
const FN_136_CALLEES: &[usize] = &[0usize, 147usize];
const FN_137_CALLEES: &[usize] = &[0usize, 147usize];
const FN_138_CALLEES: &[usize] = &[0usize, 74usize];
const FN_139_CALLEES: &[usize] = &[0usize, 74usize];
const FN_140_CALLEES: &[usize] = &[0usize, 74usize];
const FN_141_CALLEES: &[usize] = &[0usize, 74usize];
const FN_142_GLOBALS: &[usize] = &[20usize];
const FN_142_CALLEES: &[usize] = &[0usize, 35usize, 156usize];
const FN_143_CALLEES: &[usize] = &[0usize, 156usize];
const FN_144_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 16usize, 8usize, 1usize, 0usize, 158usize];
const FN_145_CALLEES: &[usize] = &[0usize, 12usize, 16usize, 1usize, 2usize, 8usize, 1usize, 158usize, 34usize];
const FN_146_CALLEES: &[usize] = &[0usize, 156usize, 1usize, 18usize, 16usize, 17usize, 0usize, 8usize, 0usize, 0usize, 158usize, 34usize];
const FN_147_GLOBALS: &[usize] = &[20usize];
const FN_147_CALLEES: &[usize] = &[0usize, 81usize, 71usize, 73usize, 82usize];
const FN_148_CALLEES: &[usize] = &[0usize, 49usize, 84usize];
const FN_149_CALLEES: &[usize] = &[0usize, 83usize, 71usize];
const FN_150_CALLEES: &[usize] = &[0usize, 17usize, 2usize, 16usize];
const FN_151_CALLEES: &[usize] = &[0usize, 73usize, 156usize, 16usize, 18usize, 2usize, 1usize, 8usize, 0usize, 158usize, 34usize, 1usize, 143usize, 0usize, 0usize, 149usize, 17usize, 150usize, 87usize];
const FN_152_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_152_CALLEES: &[usize] = &[0usize, 35usize, 156usize, 88usize, 71usize];
const FN_153_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_153_CALLEES: &[usize] = &[0usize, 35usize, 156usize, 88usize, 71usize];
const FN_154_CALLEES: &[usize] = &[0usize, 90usize, 50usize, 84usize, 156usize];
const FN_155_CALLEES: &[usize] = &[0usize, 88usize, 71usize];
const FN_156_CALLEES: &[usize] = &[0usize];
const FN_157_CALLEES: &[usize] = &[0usize];
const FN_158_CALLEES: &[usize] = &[0usize];
const FN_159_CALLEES: &[usize] = &[0usize];
const FN_160_CALLEES: &[usize] = &[0usize, 35usize];
const FN_161_CALLEES: &[usize] = &[0usize, 89usize];
const FN_162_CALLEES: &[usize] = &[0usize, 90usize];
const FN_163_CALLEES: &[usize] = &[0usize, 90usize];
const FN_164_CALLEES: &[usize] = &[0usize, 91usize];
const FN_165_CALLEES: &[usize] = &[0usize, 156usize];
const FN_166_CALLEES: &[usize] = &[0usize, 156usize];
const FN_167_CALLEES: &[usize] = &[0usize, 0usize];
const FN_168_CALLEES: &[usize] = &[0usize, 1usize, 156usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 156usize];
const FN_170_CALLEES: &[usize] = &[0usize, 156usize];
const FN_171_CALLEES: &[usize] = &[0usize, 54usize];
const FN_172_CALLEES: &[usize] = &[0usize];
const FN_173_GLOBALS: &[usize] = &[23usize];
const FN_173_CALLEES: &[usize] = &[0usize, 58usize, 2usize, 8usize];
const FN_174_CALLEES: &[usize] = &[0usize];
const FN_175_GLOBALS: &[usize] = &[23usize];
const FN_175_CALLEES: &[usize] = &[0usize, 60usize, 2usize, 8usize];
const FN_176_CALLEES: &[usize] = &[0usize, 53usize, 9usize, 143usize, 144usize, 1usize];
const FN_177_CALLEES: &[usize] = &[0usize, 9usize, 2usize, 151usize, 0usize, 143usize, 144usize, 53usize, 9usize, 20usize, 160usize, 152usize];
const FN_178_CALLEES: &[usize] = &[0usize, 1usize, 7usize, 0usize, 158usize];
const FN_179_CALLEES: &[usize] = &[0usize, 7usize, 9usize, 2usize, 0usize, 0usize, 158usize];
const FN_180_CALLEES: &[usize] = &[0usize, 3usize, 156usize, 19usize, 153usize, 1usize, 154usize, 155usize, 156usize, 0usize, 19usize, 17usize, 151usize, 144usize, 2usize, 52usize, 1usize];
const FN_181_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 19usize, 153usize, 156usize, 3usize, 157usize, 158usize, 155usize, 1usize, 0usize, 158usize];
const FN_182_CALLEES: &[usize] = &[0usize, 59usize, 54usize, 156usize];
const FN_183_CALLEES: &[usize] = &[0usize, 65usize, 54usize, 156usize];
const FN_184_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 19usize, 56usize, 59usize, 60usize, 158usize];
const FN_185_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 59usize, 158usize];
const FN_186_GLOBALS: &[usize] = &[8usize];
const FN_186_CALLEES: &[usize] = &[0usize, 142usize, 54usize, 55usize, 156usize, 13usize, 3usize, 12usize, 8usize, 144usize, 1usize, 20usize, 2usize, 17usize, 158usize];
const FN_187_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_188_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_189_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 54usize, 3usize, 6usize, 4usize, 19usize, 156usize, 144usize, 152usize, 2usize, 158usize];
const FN_190_CALLEES: &[usize] = &[0usize, 59usize];
const FN_191_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 1usize];
const FN_192_CALLEES: &[usize] = &[0usize, 20usize, 68usize, 0usize];
const FN_193_CALLEES: &[usize] = &[0usize, 3usize, 156usize, 20usize, 59usize, 1usize];
const FN_194_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 156usize, 7usize, 1usize, 158usize, 9usize, 2usize];
const FN_195_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 156usize, 20usize, 59usize, 13usize, 158usize, 3usize];
const FN_196_CALLEES: &[usize] = &[0usize, 1usize, 156usize, 20usize, 59usize, 60usize, 61usize, 7usize, 158usize, 143usize, 160usize, 2usize];
const FN_197_GLOBALS: &[usize] = &[8usize];
const FN_197_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 156usize, 19usize, 0usize, 17usize];
const FN_198_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 156usize, 1usize, 5usize, 69usize, 7usize, 158usize, 143usize, 160usize, 152usize, 156usize, 2usize];
const FN_199_CALLEES: &[usize] = &[0usize, 19usize, 153usize, 154usize, 155usize, 156usize];
const FN_200_CALLEES: &[usize] = &[0usize, 156usize, 6usize, 159usize, 160usize, 7usize, 19usize, 5usize, 0usize, 158usize];
const FN_201_CALLEES: &[usize] = &[0usize, 53usize];
const FN_202_CALLEES: &[usize] = &[0usize, 20usize, 156usize, 3usize];
const FN_203_CALLEES: &[usize] = &[0usize, 7usize, 156usize];
const FN_204_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 20usize, 3usize, 1usize, 158usize, 2usize, 7usize, 161usize];
const FN_205_CALLEES: &[usize] = &[0usize, 156usize, 2usize, 0usize, 1usize, 13usize, 4usize, 20usize, 158usize];
const FN_206_CALLEES: &[usize] = &[0usize, 52usize];
const FN_207_CALLEES: &[usize] = &[0usize];
const FN_208_CALLEES: &[usize] = &[0usize];
const FN_209_CALLEES: &[usize] = &[0usize];
const FN_210_CALLEES: &[usize] = &[0usize];
const FN_211_CALLEES: &[usize] = &[0usize];
const FN_212_CALLEES: &[usize] = &[0usize];
const FN_213_CALLEES: &[usize] = &[0usize, 157usize, 158usize, 154usize];
const FN_214_GLOBALS: &[usize] = &[25usize, 26usize, 27usize];
const FN_214_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 3usize];
const FN_215_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 77usize, 2usize, 3usize, 79usize, 108usize, 158usize];
const FN_216_CALLEES: &[usize] = &[0usize, 160usize, 156usize];
const FN_217_CALLEES: &[usize] = &[0usize, 156usize, 149usize];
const FN_218_CALLEES: &[usize] = &[0usize, 59usize];
const FN_219_CALLEES: &[usize] = &[0usize, 2usize, 156usize, 1usize, 20usize, 59usize];
const FN_220_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 1usize, 1usize, 8usize];
const FN_221_GLOBALS: &[usize] = &[5usize];
const FN_221_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 59usize, 1usize, 156usize, 3usize, 2usize, 7usize, 4usize, 158usize];
const FN_222_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 59usize, 1usize, 3usize, 54usize, 2usize, 7usize, 4usize, 158usize];
const FN_223_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 59usize, 1usize, 7usize, 3usize, 8usize, 156usize, 158usize];
const FN_224_CALLEES: &[usize] = &[0usize, 20usize, 1usize, 13usize, 4usize, 158usize];
const FN_225_CALLEES: &[usize] = &[0usize, 83usize, 13usize, 2usize, 1usize, 3usize, 158usize, 1usize, 7usize, 163usize, 156usize];
const FN_226_CALLEES: &[usize] = &[0usize, 104usize];
const FN_227_CALLEES: &[usize] = &[0usize];
const FN_228_GLOBALS: &[usize] = &[5usize];
const FN_228_CALLEES: &[usize] = &[0usize, 63usize, 161usize, 64usize, 156usize, 81usize];
const FN_229_CALLEES: &[usize] = &[0usize, 161usize];
const FN_230_CALLEES: &[usize] = &[0usize, 156usize, 1usize, 20usize, 59usize, 1usize, 80usize, 0usize, 0usize, 2usize];
const FN_231_CALLEES: &[usize] = &[0usize, 71usize, 156usize, 3usize, 3usize, 7usize];
const FN_232_CALLEES: &[usize] = &[0usize, 71usize, 156usize, 3usize];
const FN_233_CALLEES: &[usize] = &[0usize, 87usize, 156usize];
const FN_234_CALLEES: &[usize] = &[0usize, 87usize, 156usize];
const FN_235_CALLEES: &[usize] = &[0usize, 87usize, 156usize];
const FN_236_CALLEES: &[usize] = &[0usize, 87usize, 156usize];
const FN_237_CALLEES: &[usize] = &[0usize, 42usize, 72usize, 156usize];
const FN_238_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 72usize];
const FN_239_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 13usize, 72usize];
const FN_240_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 6usize, 72usize];
const FN_241_CALLEES: &[usize] = &[0usize, 156usize, 7usize, 71usize, 2usize, 4usize, 7usize, 15usize, 13usize];
const FN_242_CALLEES: &[usize] = &[0usize, 156usize, 7usize, 71usize, 5usize, 3usize, 7usize, 3usize, 0usize, 8usize];
const FN_243_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 156usize, 3usize, 158usize];
const FN_244_CALLEES: &[usize] = &[0usize, 156usize, 142usize, 72usize, 13usize, 4usize, 28usize, 6usize, 3usize, 27usize, 158usize, 97usize];
const FN_245_CALLEES: &[usize] = &[0usize, 156usize, 72usize, 13usize, 0usize, 3usize, 158usize, 97usize];
const FN_246_CALLEES: &[usize] = &[0usize, 7usize, 156usize, 71usize, 142usize, 9usize, 4usize, 3usize];
const FN_247_CALLEES: &[usize] = &[0usize, 84usize, 100usize];
const FN_248_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 98usize, 164usize, 82usize];
const FN_249_CALLEES: &[usize] = &[0usize, 7usize, 156usize, 71usize, 142usize, 9usize, 4usize, 13usize, 72usize, 10usize, 0usize];
const FN_250_CALLEES: &[usize] = &[0usize, 84usize, 103usize];
const FN_251_CALLEES: &[usize] = &[0usize, 87usize, 156usize, 99usize, 164usize, 0usize, 98usize, 82usize];
const FN_252_CALLEES: &[usize] = &[0usize, 156usize];
const FN_253_CALLEES: &[usize] = &[0usize];
const FN_254_CALLEES: &[usize] = &[0usize];
const FN_255_CALLEES: &[usize] = &[0usize, 63usize];
const FN_256_CALLEES: &[usize] = &[0usize, 64usize, 156usize];
const FN_257_CALLEES: &[usize] = &[0usize, 156usize, 110usize];
const FN_258_CALLEES: &[usize] = &[0usize, 156usize, 104usize];
const FN_259_CALLEES: &[usize] = &[0usize, 156usize, 7usize, 5usize, 20usize, 1usize, 158usize];
const FN_260_CALLEES: &[usize] = &[0usize, 20usize, 156usize];
const FN_261_CALLEES: &[usize] = &[0usize, 19usize, 156usize];
const FN_262_CALLEES: &[usize] = &[0usize, 13usize, 94usize, 3usize, 158usize];
const FN_263_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 162usize];
const FN_264_CALLEES: &[usize] = &[0usize, 1usize, 155usize];
const FN_265_CALLEES: &[usize] = &[0usize, 142usize];
const FN_266_CALLEES: &[usize] = &[0usize, 113usize, 13usize, 4usize, 3usize, 158usize];
const FN_267_CALLEES: &[usize] = &[0usize, 162usize];
const FN_268_CALLEES: &[usize] = &[0usize, 112usize];
const FN_269_GLOBALS: &[usize] = &[29usize, 30usize];
const FN_269_CALLEES: &[usize] = &[0usize, 5usize, 3usize];
const FN_270_CALLEES: &[usize] = &[0usize, 156usize, 142usize, 7usize, 4usize, 28usize, 4usize, 2usize, 27usize, 158usize, 1usize];
const FN_271_CALLEES: &[usize] = &[0usize, 71usize, 156usize, 5usize, 7usize, 2usize, 116usize, 5usize, 158usize, 7usize];
const FN_272_CALLEES: &[usize] = &[0usize, 71usize, 0usize];
const FN_273_CALLEES: &[usize] = &[0usize, 0usize];
const FN_274_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 3usize, 158usize];
const FN_275_CALLEES: &[usize] = &[0usize, 4usize, 20usize, 156usize, 113usize];
const FN_276_CALLEES: &[usize] = &[0usize, 4usize, 20usize, 156usize, 113usize, 13usize, 4usize, 3usize, 158usize, 1usize];
const FN_277_CALLEES: &[usize] = &[0usize, 116usize, 13usize, 4usize, 3usize, 158usize];
const FN_278_GLOBALS: &[usize] = &[24usize];
const FN_278_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 115usize];
const FN_279_GLOBALS: &[usize] = &[29usize, 30usize];
const FN_279_CALLEES: &[usize] = &[0usize, 71usize, 5usize, 3usize];
const FN_280_CALLEES: &[usize] = &[0usize, 1usize, 157usize, 158usize, 154usize];
const FN_281_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 156usize, 4usize, 4usize, 2usize, 158usize];
const FN_282_CALLEES: &[usize] = &[0usize, 114usize, 13usize, 156usize, 3usize, 162usize, 158usize];
const FN_283_CALLEES: &[usize] = &[0usize, 156usize, 122usize];
const FN_284_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 162usize];
const FN_285_CALLEES: &[usize] = &[0usize, 59usize];
const FN_286_CALLEES: &[usize] = &[0usize, 59usize];
const FN_287_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_288_CALLEES: &[usize] = &[0usize, 2usize, 7usize, 156usize];
const FN_289_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 156usize, 4usize, 4usize, 2usize, 158usize, 1usize, 154usize, 6usize, 112usize, 107usize];
const FN_290_CALLEES: &[usize] = &[0usize, 156usize, 159usize, 122usize, 0usize, 162usize, 4usize, 13usize, 3usize, 158usize];
const FN_291_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_292_GLOBALS: &[usize] = &[24usize, 32usize];
const FN_292_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 5usize];
const FN_293_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_294_CALLEES: &[usize] = &[0usize, 3usize, 73usize];
const FN_295_GLOBALS: &[usize] = &[24usize];
const FN_295_CALLEES: &[usize] = &[0usize, 59usize, 76usize];
const FN_296_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 162usize, 159usize, 122usize, 71usize, 115usize];
const FN_297_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 131usize];
const FN_298_CALLEES: &[usize] = &[0usize, 127usize, 156usize, 0usize, 59usize];
const FN_299_GLOBALS: &[usize] = &[24usize];
const FN_299_CALLEES: &[usize] = &[0usize, 59usize];
const FN_300_GLOBALS: &[usize] = &[24usize];
const FN_300_CALLEES: &[usize] = &[0usize, 59usize, 0usize, 156usize, 0usize, 2usize, 162usize];
const FN_301_CALLEES: &[usize] = &[0usize, 3usize, 74usize];
const FN_302_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_303_GLOBALS: &[usize] = &[24usize];
const FN_303_CALLEES: &[usize] = &[0usize, 59usize, 75usize];
const FN_304_GLOBALS: &[usize] = &[24usize];
const FN_304_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 2usize, 0usize, 105usize, 61usize, 106usize];
const FN_305_CALLEES: &[usize] = &[0usize, 6usize, 156usize, 165usize];
const FN_306_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_307_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_308_CALLEES: &[usize] = &[0usize, 4usize, 156usize, 162usize, 7usize, 71usize, 4usize, 2usize, 4usize, 2usize, 158usize];
const FN_309_CALLEES: &[usize] = &[0usize, 13usize, 59usize, 156usize, 3usize, 158usize];
const FN_310_GLOBALS: &[usize] = &[24usize];
const FN_310_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 122usize, 159usize, 61usize, 13usize, 3usize, 158usize];
const FN_311_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_312_GLOBALS: &[usize] = &[28usize];
const FN_312_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 3usize, 158usize];
const FN_313_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 156usize, 162usize, 3usize, 158usize];
const FN_314_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 162usize];
const FN_315_CALLEES: &[usize] = &[0usize, 20usize, 156usize, 111usize];
const FN_316_CALLEES: &[usize] = &[0usize, 20usize, 156usize, 13usize, 4usize, 3usize, 158usize, 1usize];
const FN_317_CALLEES: &[usize] = &[0usize, 137usize, 3usize, 2usize, 156usize, 63usize, 86usize, 165usize, 122usize, 64usize, 124usize, 0usize];
const FN_318_CALLEES: &[usize] = &[0usize, 156usize, 120usize, 0usize, 162usize, 122usize, 71usize];
const FN_319_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 3usize, 72usize, 162usize, 158usize, 120usize, 0usize, 4usize, 122usize];
const FN_320_GLOBALS: &[usize] = &[24usize];
const FN_320_CALLEES: &[usize] = &[0usize, 119usize, 156usize, 13usize, 0usize, 59usize, 3usize, 118usize, 0usize, 154usize, 4usize, 0usize, 3usize, 7usize, 4usize, 1usize, 158usize];
const FN_321_CALLEES: &[usize] = &[0usize, 121usize, 155usize, 156usize, 2usize];
const FN_322_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 3usize, 4usize, 158usize, 120usize, 0usize, 162usize, 159usize, 122usize, 71usize];
const FN_323_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 3usize, 1usize, 4usize, 158usize, 120usize, 0usize, 162usize, 122usize, 71usize, 159usize, 14usize];
const FN_324_CALLEES: &[usize] = &[0usize, 156usize, 72usize, 0usize];
const FN_325_CALLEES: &[usize] = &[0usize, 0usize, 156usize];
const FN_326_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 13usize, 72usize, 3usize, 158usize];
const FN_327_CALLEES: &[usize] = &[0usize, 115usize, 121usize, 154usize, 156usize, 0usize, 162usize, 72usize, 0usize, 0usize];
const FN_328_CALLEES: &[usize] = &[0usize, 162usize, 156usize, 71usize, 13usize, 3usize, 21usize, 72usize, 2usize, 113usize, 114usize, 3usize, 2usize];
const FN_329_GLOBALS: &[usize] = &[28usize];
const FN_329_CALLEES: &[usize] = &[0usize, 13usize, 71usize, 3usize, 156usize, 21usize, 72usize, 2usize, 113usize, 114usize, 3usize, 2usize];
const FN_330_CALLEES: &[usize] = &[0usize, 156usize, 3usize, 124usize, 71usize, 115usize, 121usize, 154usize, 140usize, 2usize, 135usize, 127usize, 0usize, 59usize];
const FN_331_CALLEES: &[usize] = &[0usize, 71usize, 113usize, 156usize, 114usize, 3usize, 124usize, 115usize, 15usize, 154usize];
const FN_332_CALLEES: &[usize] = &[0usize, 156usize, 6usize];
const FN_333_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 7usize];
const FN_334_GLOBALS: &[usize] = &[24usize, 34usize, 29usize];
const FN_334_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 0usize, 59usize, 3usize, 73usize, 71usize, 0usize, 154usize, 4usize, 61usize, 74usize, 115usize, 1usize, 5usize, 2usize, 158usize];
const FN_335_CALLEES: &[usize] = &[0usize, 147usize, 156usize, 0usize];
const FN_336_CALLEES: &[usize] = &[0usize, 10usize, 149usize];
const FN_337_GLOBALS: &[usize] = &[24usize, 34usize, 29usize];
const FN_337_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 73usize, 61usize, 74usize, 71usize, 115usize, 5usize, 2usize];
const FN_338_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 3usize, 72usize, 162usize, 158usize, 137usize, 63usize, 86usize, 165usize, 122usize, 6usize, 64usize, 159usize, 70usize];
const FN_339_CALLEES: &[usize] = &[0usize, 155usize, 156usize, 64usize, 122usize];
const FN_340_CALLEES: &[usize] = &[0usize, 130usize, 149usize];
const FN_341_CALLEES: &[usize] = &[0usize, 9usize, 149usize];
const FN_342_CALLEES: &[usize] = &[0usize, 86usize, 156usize, 165usize, 122usize, 6usize, 64usize, 159usize, 70usize];
const FN_343_CALLEES: &[usize] = &[0usize, 156usize, 64usize, 122usize];
const FN_344_CALLEES: &[usize] = &[0usize, 156usize, 102usize, 63usize, 72usize, 13usize, 3usize, 162usize, 158usize, 7usize, 5usize, 130usize];
const FN_345_CALLEES: &[usize] = &[0usize, 138usize, 127usize, 156usize, 63usize, 9usize];
const FN_346_CALLEES: &[usize] = &[0usize, 156usize, 72usize, 0usize, 71usize, 115usize, 122usize, 154usize, 144usize, 120usize];
const FN_347_CALLEES: &[usize] = &[0usize, 156usize, 3usize, 71usize, 115usize, 122usize, 154usize, 144usize, 120usize];
const FN_348_CALLEES: &[usize] = &[0usize, 72usize, 156usize, 3usize, 71usize, 115usize, 122usize, 154usize, 121usize, 112usize];
const FN_349_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 71usize, 115usize, 11usize];
const FN_350_GLOBALS: &[usize] = &[24usize];
const FN_350_CALLEES: &[usize] = &[0usize, 119usize, 156usize, 13usize, 0usize, 59usize, 3usize, 118usize, 71usize, 113usize, 2usize, 154usize, 11usize, 4usize, 158usize];
const FN_351_GLOBALS: &[usize] = &[24usize];
const FN_351_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 0usize, 59usize, 3usize, 61usize, 158usize];
const FN_352_CALLEES: &[usize] = &[0usize, 71usize, 113usize, 156usize, 121usize, 155usize, 0usize, 59usize, 134usize, 129usize, 142usize, 143usize, 114usize, 13usize, 154usize, 14usize];
const FN_353_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_354_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_355_GLOBALS: &[usize] = &[24usize];
const FN_355_CALLEES: &[usize] = &[0usize, 0usize, 156usize, 0usize, 61usize, 59usize, 0usize];
const FN_356_CALLEES: &[usize] = &[0usize, 0usize, 156usize, 0usize];
const FN_357_CALLEES: &[usize] = &[0usize, 71usize, 113usize, 75usize, 156usize, 121usize, 155usize, 129usize, 142usize, 143usize, 130usize, 114usize, 2usize];
const FN_358_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 0usize, 71usize, 142usize, 3usize, 158usize];
const FN_359_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 3usize, 124usize, 71usize, 115usize, 122usize, 154usize, 0usize, 142usize, 3usize, 158usize];
const FN_360_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 123usize, 115usize, 114usize, 72usize, 0usize, 71usize, 122usize, 154usize, 0usize, 162usize, 124usize, 142usize, 3usize, 158usize];
const FN_361_CALLEES: &[usize] = &[0usize, 128usize, 154usize, 156usize, 155usize, 141usize, 64usize, 122usize, 138usize, 2usize, 135usize, 134usize, 136usize, 0usize, 162usize, 6usize];
const FN_362_CALLEES: &[usize] = &[0usize, 113usize, 156usize, 122usize, 126usize, 148usize, 155usize, 114usize, 15usize, 0usize];
const FN_363_CALLEES: &[usize] = &[0usize, 113usize, 156usize, 122usize, 121usize, 154usize, 155usize, 0usize, 59usize, 114usize, 159usize, 126usize, 148usize, 2usize, 15usize, 0usize];
const FN_364_CALLEES: &[usize] = &[0usize, 2usize, 156usize, 122usize, 0usize, 4usize, 159usize, 162usize, 118usize, 71usize, 122usize, 154usize, 129usize, 11usize, 121usize, 59usize, 134usize, 119usize, 2usize];
const FN_365_CALLEES: &[usize] = &[0usize, 127usize, 156usize, 159usize, 122usize, 0usize, 162usize, 71usize, 2usize, 4usize, 13usize, 3usize, 7usize, 4usize, 158usize, 12usize, 138usize];
const FN_366_GLOBALS: &[usize] = &[26usize, 27usize];
const FN_366_CALLEES: &[usize] = &[0usize, 156usize, 3usize, 5usize, 142usize, 0usize];
const FN_367_CALLEES: &[usize] = &[0usize, 1usize, 154usize];
const FN_368_CALLEES: &[usize] = &[0usize, 72usize, 156usize, 3usize, 71usize, 115usize, 122usize, 154usize, 144usize, 151usize];
const FN_369_GLOBALS: &[usize] = &[25usize];
const FN_369_CALLEES: &[usize] = &[0usize, 71usize, 3usize, 156usize, 5usize, 150usize, 0usize, 115usize, 1usize, 135usize];
const FN_370_CALLEES: &[usize] = &[0usize, 72usize, 13usize, 156usize, 3usize, 162usize, 4usize, 158usize];
const FN_371_CALLEES: &[usize] = &[0usize, 115usize, 156usize, 159usize, 122usize, 146usize, 20usize, 4usize, 142usize];
const FN_372_CALLEES: &[usize] = &[0usize, 156usize];
const FN_373_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 71usize, 113usize, 121usize, 155usize];
const FN_374_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 3usize, 1usize, 158usize];
const FN_375_CALLEES: &[usize] = &[0usize, 0usize, 20usize, 156usize, 142usize];
const FN_376_CALLEES: &[usize] = &[0usize, 0usize, 20usize, 156usize, 142usize, 13usize, 4usize, 3usize, 158usize, 1usize];
const FN_377_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_378_CALLEES: &[usize] = &[0usize, 156usize, 4usize, 12usize];
const FN_379_CALLEES: &[usize] = &[0usize, 72usize, 3usize, 156usize, 124usize, 71usize, 115usize, 1usize, 0usize, 154usize];
const FN_380_GLOBALS: &[usize] = &[25usize, 26usize, 27usize];
const FN_380_CALLEES: &[usize] = &[0usize, 71usize, 3usize, 5usize, 156usize, 140usize, 125usize, 77usize, 2usize, 72usize, 4usize, 0usize, 113usize, 141usize];
const FN_381_GLOBALS: &[usize] = &[25usize];
const FN_381_CALLEES: &[usize] = &[0usize, 2usize, 2usize, 156usize, 0usize, 162usize, 71usize, 4usize, 4usize, 13usize, 3usize, 7usize, 4usize, 158usize, 12usize, 59usize, 0usize, 114usize, 154usize, 12usize];
const FN_382_CALLEES: &[usize] = &[0usize, 122usize, 156usize, 155usize, 152usize, 13usize, 0usize, 154usize, 4usize, 158usize];
const FN_383_CALLEES: &[usize] = &[0usize, 108usize, 153usize, 107usize];
const FN_384_CALLEES: &[usize] = &[0usize, 110usize, 154usize, 109usize, 156usize];
const FN_385_CALLEES: &[usize] = &[156usize];
const FN_407_CALLEES: &[usize] = &[156usize];
const FN_408_CALLEES: &[usize] = &[156usize];
const FN_411_CALLEES: &[usize] = &[156usize];
const FN_414_CALLEES: &[usize] = &[148usize];
const FN_416_CALLEES: &[usize] = &[156usize];
const FN_419_CALLEES: &[usize] = &[156usize];
const FN_428_CALLEES: &[usize] = &[156usize];
const FN_429_CALLEES: &[usize] = &[156usize];
const FN_432_CALLEES: &[usize] = &[156usize];
const FN_434_CALLEES: &[usize] = &[156usize];
const FN_435_CALLEES: &[usize] = &[156usize];
const FN_437_CALLEES: &[usize] = &[156usize];
const FN_438_CALLEES: &[usize] = &[156usize];
const FN_439_CALLEES: &[usize] = &[162usize];
const FN_441_CALLEES: &[usize] = &[161usize];
const FN_442_CALLEES: &[usize] = &[156usize];
const FN_444_CALLEES: &[usize] = &[156usize];
const FN_448_CALLEES: &[usize] = &[0usize, 156usize, 155usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b817d5743d83, step: None, globals: &[], callees: FN_323_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_91042a9fd245, step: None, globals: &[], callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_435afa3fa411, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_435afa3fa411_step), globals: &[], callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_9bdb6ea79e7a, step: None, globals: &[], callees: FN_360_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_d517268cb3f2, step: None, globals: &[], callees: FN_379_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_991075b9937e, step: None, globals: &[], callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_59871c6cc259, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_59871c6cc259_step), globals: &[], callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_269ed3315896, step: None, globals: &[], callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5b6ec500f6f8, step: None, globals: &[], callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_0ac5780a4512, step: None, globals: &[], callees: FN_376_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_dcfb91efad95, step: None, globals: &[], callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_90e532a43c49, step: Some(ctb_wasm_sub_85899_99792_5::ChunkFns::f_90e532a43c49_step), globals: &[], callees: FN_363_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_a1f5bb06f19d, step: None, globals: &[], callees: FN_373_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da2266d64bd1, step: None, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_7b0537c5e408, step: None, globals: &[], callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_288b79c68891, step: None, globals: FN_320_GLOBALS, callees: FN_320_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_da7c25e54a34, step: None, globals: &[], callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0f40f7ed4a49, step: None, globals: &[], callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_0797209896bd, step: None, globals: &[], callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5854868cae17, step: None, globals: &[], callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_7c8534d6ce9f, step: Some(ctb_wasm_sub_85900_04292::ChunkFns::f_7c8534d6ce9f_step), globals: &[], callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_3da758d6a373, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_3da758d6a373_step), globals: &[], callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_ce275cd22a80, step: None, globals: &[], callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_a62a7501dc4c, step: None, globals: &[], callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_bff74eab5e9d, step: None, globals: FN_350_GLOBALS, callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_99b30a2f8023, step: None, globals: FN_351_GLOBALS, callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_7b5065e5ca9e, step: None, globals: &[], callees: FN_361_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_b91d5387f1ea, step: None, globals: FN_334_GLOBALS, callees: FN_334_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_b74a6895c4be, step: None, globals: FN_380_GLOBALS, callees: FN_380_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_5c635410bddb, step: None, globals: &[], callees: FN_382_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a7e73fa05f05, step: None, globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5c06f1814f81, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8ba6a77ef47c, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94_step), globals: FN_87_GLOBALS, callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5b9a8ea9dc49, step: None, globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_90_GLOBALS, callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_91_GLOBALS, callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4f67b78c75ce, step: None, globals: FN_92_GLOBALS, callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_59e94571c701, step: None, globals: FN_93_GLOBALS, callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7b2c35be9d49, step: None, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_74a9fa2bfe0a, step: None, globals: FN_99_GLOBALS, callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4fbf59feb15f, step: None, globals: FN_100_GLOBALS, callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd26bdb27e07, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2e4d9f5b106a, step: None, globals: FN_116_GLOBALS, callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705_step), globals: &[], callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_98dff3b8d075, step: None, globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6d4f85b73052, step: None, globals: &[], callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b877ff870bd7, step: None, globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c98619de64a4, step: None, globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_194959f8417c, step: None, globals: &[], callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_932fef2939d1, step: None, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_09800fe9ca29, step: None, globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5_step), globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67_step), globals: &[], callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b_step), globals: FN_147_GLOBALS, callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388_step), globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f_step), globals: &[], callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3d62550f8c7b, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_7b2673a6e437, step: None, globals: &[], callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_177e46f9a897, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9aaed9dd0ad1, step: None, globals: FN_153_GLOBALS, callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8f8506d6df3c, step: None, globals: &[], callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50_step), globals: &[], callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4d14c603695c, step: None, globals: &[], callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a_step), globals: &[], callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d1b11ed3f241, step: None, globals: &[], callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_8950e55cf334, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_04b5dc12a38b, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_dbf6166cb0a4, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_aec8a7332769, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2e367e131bdc, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_12070b02595d, step: None, globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2ffc4f64548a, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_fdd54a07dc94, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_cd08df52955e, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_d9a21be549c4, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_d9a21be549c4_step), globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_9f4c4c0374ea, step: None, globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_6bc112fd1abb, step: None, globals: &[], callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2daa493a7686, step: None, globals: &[], callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b52072b004d7, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_b52072b004d7_step), globals: &[], callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b96fbe172a93, step: None, globals: &[], callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_e4005556be57, step: None, globals: &[], callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5ce2792a1f1f, step: None, globals: FN_329_GLOBALS, callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_c16f79ef7d64, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_c16f79ef7d64_step), globals: &[], callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_d3f25ae6c9ba, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_d3f25ae6c9ba_step), globals: &[], callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_046c7d06473a, step: None, globals: &[], callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_08eeae167496, step: Some(ctb_wasm_sub_85899_99792_5::ChunkFns::f_08eeae167496_step), globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_332ff1f852b1, step: None, globals: &[], callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_2bee69eae73b, step: None, globals: &[], callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_24f235dea10b, step: None, globals: &[], callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_8deab181b043, step: None, globals: &[], callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_bfe5de2566e2, step: None, globals: &[], callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_dfff0766e49b, step: None, globals: &[], callees: FN_368_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6aaeb26bd959, step: None, globals: FN_369_GLOBALS, callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_1cdb84a44567, step: None, globals: &[], callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_991400c9c88c, step: None, globals: &[], callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_9817a965a0ec, step: None, globals: &[], callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_63ba69e7ea54, step: None, globals: &[], callees: FN_375_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_0458d7b64eaa, step: None, globals: &[], callees: FN_378_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_414_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6b201c7793d9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0135d9aa351d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_05275c674cef, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_17e7d6020573, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ea9d9ce995ad, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d173a6c779a9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_21fc3127218b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_364f639db195, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_435_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_439_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_441_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_444_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3703e1ea6014, step: None, globals: &[], callees: FN_42_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_069bfa53719d, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_411_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_419_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_429_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_432_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_437_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_7c382c975385, step: None, globals: &[], callees: FN_316_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_a9b354a3b929, step: Some(ctb_wasm_sub_85900_04292::ChunkFns::f_a9b354a3b929_step), globals: FN_300_GLOBALS, callees: FN_300_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_bf8c929a0c0b, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_9213231b1a98, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_55ae44798bb7, step: None, globals: &[], callees: FN_315_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_be535a04e70d, step: None, globals: &[], callees: FN_311_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_7bf55ae11c57, step: None, globals: &[], callees: FN_353_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_63d5328cb85d, step: None, globals: &[], callees: FN_354_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_23dba6d7dd06, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f681612d625d, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_1db5af19703a, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_e3c5746bce6c, step: None, globals: FN_355_GLOBALS, callees: FN_355_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ca2f44c9c36d, step: None, globals: &[], callees: FN_356_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_407_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_434_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_438_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b7aa7a0cf1a, step: None, globals: &[], callees: FN_199_CALLEES },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8d2498732f32, step: None, globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a_step), globals: &[], callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_6b0b72a523bd, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_e9d910f2850b, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_af70e6f6b98e, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2bd2a6484e4c, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f05c740771f1, step: None, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_686b6e76d75b, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_2e082b220194, step: None, globals: &[], callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_779cd80c722b, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6a5b733dfe02, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_1520f078f33c, step: None, globals: &[], callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_2dbdaa9f22ef, step: None, globals: &[], callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_226d7b6fab88, step: None, globals: FN_310_GLOBALS, callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_63d63a138a99, step: None, globals: &[], callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_ed0cd21837b5, step: None, globals: &[], callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_416_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_051d0f6d698c, step: None, globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_d34b5319eb40, step: None, globals: &[], callees: FN_287_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_91724bba92b0, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8784b6b05afe, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3de003086be6, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ad3879a41b90, step: None, globals: FN_68_GLOBALS, callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ba147d615bd8, step: None, globals: FN_69_GLOBALS, callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_70_GLOBALS, callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_71_GLOBALS, callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_72_GLOBALS, callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074_step), globals: FN_82_GLOBALS, callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8_step), globals: FN_83_GLOBALS, callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5d1809e7ac76, step: None, globals: FN_84_GLOBALS, callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5065397f1541, step: None, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3739361f4d86, step: None, globals: &[], callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8450c6613461, step: None, globals: &[], callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d665406e3926, step: None, globals: &[], callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bb49ba0df57a, step: None, globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8_step), globals: &[], callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab_step), globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64_step), globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e8d866d5258f, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_425cd097561c, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7_step), globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1_step), globals: FN_130_GLOBALS, callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_131_GLOBALS, callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_132_GLOBALS, callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c36970612d37, step: None, globals: FN_142_GLOBALS, callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0ad35ae415c3, step: None, globals: &[], callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e35c60480e6f, step: None, globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311_step), globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0f10e0a30bb9, step: None, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae102363b7e9, step: None, globals: FN_173_GLOBALS, callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_57f7b3f30fad, step: None, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_917f968a4d01, step: None, globals: FN_175_GLOBALS, callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_afc9c260653b, step: None, globals: &[], callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ecbcd2f7b6b1, step: None, globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f951fcb23ee0, step: None, globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_fb3aea01b1b3, step: None, globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4c16c9740699, step: None, globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_01311bf54532, step: None, globals: &[], callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_75975c09d77c, step: None, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_353248f84b3c, step: None, globals: FN_197_GLOBALS, callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_97575159cb9b, step: None, globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_ef343691739d, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_015f9073be43, step: None, globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_a70e338d47a6, step: None, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4d70bf5b84f6, step: None, globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_2c4dd4deba78, step: None, globals: FN_214_GLOBALS, callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_a633aa78ba0f, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5c11e72c9404, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_893b80a6c42d, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4526cf51de46, step: None, globals: FN_221_GLOBALS, callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_6b05a37ac1fc, step: None, globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f70fe3715667, step: None, globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4c7e2ea3afe7, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_4c7e2ea3afe7_step), globals: FN_228_GLOBALS, callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_c675129cb49a, step: None, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2cbd5487bc41, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_d80fdede095e, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_d80fdede095e_step), globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_277cb44041a6, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_946613f73e82, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b9ce76c70f81, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_78b7f76e460f, step: None, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_14486b61afd1, step: None, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_624323577f60, step: None, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_69a671db8554, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0183d77b7d63, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0183d77b7d63_step), globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6d0e7c9d7845, step: None, globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0a9a4785c60a, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0a9a4785c60a_step), globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ef8b50543f8d, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_ef8b50543f8d_step), globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5d83dd576e51, step: None, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_674b7c311096, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_674b7c311096_step), globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_39e42491238e, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_32eeb58b33eb, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_32eeb58b33eb_step), globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_ff549a208b37, step: None, globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_47accd0da995, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4907ab3a3b02, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_4907ab3a3b02_step), globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4907ab3a3b02, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_4907ab3a3b02_step), globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6475fa024a46, step: None, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_13380c453510, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_68399f191b75, step: None, globals: FN_269_GLOBALS, callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_b929a22c04da, step: None, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_82f74da807e0, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_82f74da807e0_step), globals: &[], callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_39a5a4c96503, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_39a5a4c96503_step), globals: FN_278_GLOBALS, callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_b79fbdbb0255, step: None, globals: FN_279_GLOBALS, callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_aad5346ca32a, step: None, globals: &[], callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_c5cf3b94cb66, step: None, globals: &[], callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_7db34f0f0aaa, step: None, globals: &[], callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_13f1e942dbfa, step: None, globals: &[], callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_52638b574c01, step: None, globals: &[], callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b7ba489a6aae, step: None, globals: &[], callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_8f78088c7159, step: None, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4f7eecfe58d8, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_ebe895c80e09, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_a6b6e44380da, step: None, globals: &[], callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_98d4f7574afc, step: None, globals: FN_292_GLOBALS, callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_2e3c70c83131, step: None, globals: &[], callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d_step), globals: &[], callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db_step), globals: FN_295_GLOBALS, callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_898733027aaf, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_898733027aaf_step), globals: &[], callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_49acadc9945d, step: None, globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_bbddbcb13af0, step: None, globals: FN_299_GLOBALS, callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d_step), globals: &[], callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_d7254f2bac24, step: None, globals: &[], callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db_step), globals: FN_303_GLOBALS, callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_beec86d9526c, step: None, globals: FN_304_GLOBALS, callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_766c7cced40b, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_9d4377adb44a, step: None, globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5030769180d2, step: None, globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_754b80282c2c, step: None, globals: &[], callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_ab09ab8e028e, step: None, globals: &[], callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_406a367d13af, step: None, globals: &[], callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_30ba28b0780c, step: None, globals: FN_337_GLOBALS, callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_41a17872f38f, step: None, globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_da4d734404c1, step: None, globals: &[], callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_b1fe8061a79c, step: None, globals: FN_366_GLOBALS, callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_a22b85ae0512, step: None, globals: &[], callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_6514e37d666d, step: None, globals: &[], callees: FN_377_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_d4ddfac045bd, step: None, globals: FN_381_GLOBALS, callees: FN_381_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_76a9d0cc32a1, step: Some(ctb_wasm_sub_85900_04292::ChunkFns::f_76a9d0cc32a1_step), globals: &[], callees: FN_383_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_774b4930254a, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_774b4930254a_step), globals: &[], callees: FN_384_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_442_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_8e3732c17bba, step: None, globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_56e04e8bb4be, step: None, globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_2db8e1ab4828, step: None, globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_165_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e02f22d19586, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_edef68562519, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1cb2594471c2, step: None, globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7_step), globals: &[], callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9_step), globals: &[], callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_385_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_408_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_428_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_ddef7396f086, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_ef50be3052ea, step: None, globals: FN_312_GLOBALS, callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_8d196c50ff40, step: None, globals: &[], callees: FN_374_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_448_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85900_04292::ChunkFns::f_2598b6553aa7, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i64_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I64_RET_I32,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I64_I32_RET_I32,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i64_ret_i32: BOUND_SIG_P_I32_I32_I64_RET_I32,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i64_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_RET_I64,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I64_I32_RET_I64,
    sig_p_i32_i64_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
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
    (2228243u128, [0x84, 0x66, 0x19, 0xb9, 0x50, 0xcd, 0x34, 0xfb, 0x62, 0x99, 0x7b, 0xb2, 0xff, 0x48, 0xc6, 0x89, 0xa1, 0x12, 0x24, 0xbe, 0x41, 0x59, 0x7e, 0xb1, 0x67, 0x8b, 0xb9, 0x2e, 0xda, 0x2b, 0xb5, 0xa8]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85900_04292/f19@l8590029617",
    accounting_version: 2u32,
    wasm_sha256: [0x0a, 0x98, 0x43, 0x0c, 0xd7, 0x46, 0xfd, 0x20, 0x12, 0xf1, 0x06, 0x97, 0x2d, 0x7a, 0x04, 0x10, 0x07, 0xc7, 0x55, 0x2c, 0x31, 0x34, 0xad, 0xb0, 0x76, 0x78, 0xf1, 0x43, 0x4d, 0x8b, 0x91, 0x40],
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
    let g37: i32 = 256i32;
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
    vm.heap_ptr = g37;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24, g25, g26, g27, g28, g29, g30, g31, g32, g33, g34, g35, g36];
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

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize, 32usize, 33usize, 34usize, 35usize, 36usize, 37usize, 38usize, 39usize, 40usize, 41usize, 42usize, 43usize, 44usize, 45usize, 46usize, 47usize, 48usize, 49usize, 50usize, 51usize, 52usize, 53usize, 54usize, 55usize, 56usize, 57usize, 58usize, 59usize, 60usize, 61usize, 62usize, 63usize, 64usize, 65usize, 66usize, 67usize, 68usize, 69usize, 70usize, 71usize, 72usize, 73usize, 74usize, 75usize, 76usize, 77usize, 78usize, 79usize, 80usize, 81usize, 82usize, 83usize, 84usize, 85usize, 86usize, 87usize, 88usize, 89usize, 90usize, 91usize, 92usize, 93usize, 94usize, 95usize, 96usize, 97usize, 98usize, 99usize, 100usize, 101usize, 102usize, 103usize, 104usize, 105usize, 106usize, 107usize, 108usize, 109usize, 110usize, 111usize, 112usize, 113usize, 114usize, 115usize, 116usize, 117usize, 118usize, 119usize, 120usize, 121usize, 122usize, 123usize, 124usize, 125usize, 126usize, 127usize, 128usize, 129usize, 130usize, 131usize, 132usize, 133usize, 134usize, 135usize, 136usize, 137usize, 138usize, 139usize, 140usize, 141usize, 142usize, 143usize, 144usize, 145usize, 146usize, 147usize, 148usize, 149usize, 150usize, 151usize, 152usize, 153usize, 154usize, 155usize, 156usize, 157usize, 158usize, 159usize, 160usize, 161usize, 162usize, 163usize, 164usize, 165usize, 166usize, 167usize, 168usize, 169usize, 170usize, 171usize, 172usize, 173usize, 174usize, 175usize, 176usize, 177usize, 178usize, 179usize, 180usize, 181usize, 182usize, 183usize, 184usize, 185usize, 186usize, 187usize, 188usize, 189usize, 190usize, 191usize, 192usize, 193usize, 194usize, 195usize, 196usize, 197usize, 198usize, 199usize, 200usize, 201usize, 202usize, 203usize, 204usize, 205usize, 206usize, 207usize, 208usize, 209usize, 210usize, 211usize, 212usize, 213usize, 214usize, 215usize, 216usize, 217usize, 218usize, 219usize, 220usize, 221usize, 222usize, 223usize, 224usize, 225usize, 226usize, 227usize, 228usize, 229usize, 230usize, 231usize, 232usize, 233usize, 234usize, 235usize, 236usize, 237usize, 238usize, 239usize, 240usize, 241usize, 242usize, 243usize, 244usize, 245usize, 246usize, 247usize, 248usize, 249usize, 250usize, 251usize, 252usize, 253usize, 254usize, 255usize, 256usize, 257usize, 258usize, 259usize, 260usize, 261usize, 262usize, 263usize, 264usize, 265usize, 266usize, 267usize, 268usize, 269usize, 270usize, 271usize, 272usize, 273usize, 274usize, 275usize, 276usize, 277usize, 278usize, 279usize, 280usize, 281usize, 282usize, 283usize, 284usize, 285usize, 286usize, 287usize, 288usize, 289usize, 290usize, 291usize, 292usize, 293usize, 294usize, 295usize, 296usize, 297usize, 298usize, 299usize, 300usize, 301usize, 302usize, 303usize, 304usize, 305usize, 306usize, 307usize, 308usize, 309usize, 310usize, 311usize, 312usize, 313usize, 314usize, 315usize, 316usize, 317usize, 318usize, 319usize, 320usize, 321usize, 322usize, 323usize, 324usize, 325usize, 326usize, 327usize, 328usize, 329usize, 330usize, 331usize, 332usize, 333usize, 334usize, 335usize, 336usize, 337usize, 338usize, 339usize, 340usize, 341usize, 342usize, 343usize, 344usize, 345usize, 346usize, 347usize, 348usize, 349usize, 350usize, 351usize, 352usize, 353usize, 354usize, 355usize, 356usize, 357usize, 358usize, 359usize, 360usize, 361usize, 362usize, 363usize, 364usize, 365usize, 366usize, 367usize, 368usize, 369usize, 370usize, 371usize, 372usize, 373usize, 374usize, 375usize, 376usize, 377usize, 378usize, 379usize, 380usize, 381usize, 382usize, 383usize, 384usize, 385usize, 386usize, 387usize, 388usize, 389usize, 390usize, 391usize, 392usize];
const FN_0_CALLEES: &[usize] = &[156usize];
const FN_1_CALLEES: &[usize] = &[0usize, 156usize];
const FN_2_CALLEES: &[usize] = &[0usize, 156usize];
const FN_3_CALLEES: &[usize] = &[0usize, 156usize];
const FN_4_CALLEES: &[usize] = &[0usize, 156usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 156usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 8usize, 156usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 9usize, 156usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 156usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 10usize, 156usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 156usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 5usize, 156usize];
const FN_12_CALLEES: &[usize] = &[0usize, 142usize];
const FN_13_CALLEES: &[usize] = &[0usize, 142usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 156usize];
const FN_19_CALLEES: &[usize] = &[0usize, 156usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 156usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 156usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 142usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 156usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 156usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 156usize];
const FN_29_CALLEES: &[usize] = &[0usize, 156usize];
const FN_30_CALLEES: &[usize] = &[0usize, 156usize];
const FN_31_CALLEES: &[usize] = &[0usize, 156usize];
const FN_32_CALLEES: &[usize] = &[0usize, 156usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 143usize, 0usize, 156usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 143usize, 1usize, 156usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 156usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 156usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 143usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 143usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 144usize];
const FN_40_CALLEES: &[usize] = &[0usize, 144usize];
const FN_41_CALLEES: &[usize] = &[0usize, 144usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 143usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 156usize, 143usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 142usize, 156usize, 2usize, 157usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 145usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 156usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 156usize];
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
const FN_57_CALLEES: &[usize] = &[0usize, 156usize];
const FN_58_CALLEES: &[usize] = &[0usize, 156usize];
const FN_59_CALLEES: &[usize] = &[0usize, 0usize];
const FN_60_CALLEES: &[usize] = &[0usize];
const FN_61_CALLEES: &[usize] = &[0usize, 156usize];
const FN_62_CALLEES: &[usize] = &[0usize, 2usize];
const FN_63_CALLEES: &[usize] = &[0usize, 156usize];
const FN_64_CALLEES: &[usize] = &[0usize, 156usize];
const FN_65_CALLEES: &[usize] = &[0usize, 156usize];
const FN_66_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_66_CALLEES: &[usize] = &[0usize, 12usize, 156usize];
const FN_67_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_67_CALLEES: &[usize] = &[0usize, 14usize, 156usize, 13usize];
const FN_68_GLOBALS: &[usize] = &[1usize];
const FN_68_CALLEES: &[usize] = &[0usize, 156usize];
const FN_69_GLOBALS: &[usize] = &[1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 20usize, 156usize, 11usize];
const FN_70_GLOBALS: &[usize] = &[1usize];
const FN_70_CALLEES: &[usize] = &[0usize, 156usize];
const FN_71_GLOBALS: &[usize] = &[1usize];
const FN_71_CALLEES: &[usize] = &[0usize, 8usize, 156usize];
const FN_72_GLOBALS: &[usize] = &[1usize];
const FN_72_CALLEES: &[usize] = &[0usize, 9usize, 156usize];
const FN_73_CALLEES: &[usize] = &[0usize, 146usize];
const FN_74_CALLEES: &[usize] = &[0usize, 146usize];
const FN_75_CALLEES: &[usize] = &[0usize];
const FN_76_CALLEES: &[usize] = &[0usize, 40usize];
const FN_77_CALLEES: &[usize] = &[0usize, 40usize];
const FN_78_CALLEES: &[usize] = &[0usize, 40usize];
const FN_79_CALLEES: &[usize] = &[0usize, 13usize, 6usize, 12usize];
const FN_80_CALLEES: &[usize] = &[0usize, 13usize, 7usize, 12usize];
const FN_81_CALLEES: &[usize] = &[0usize, 13usize, 8usize, 12usize];
const FN_82_GLOBALS: &[usize] = &[15usize];
const FN_82_CALLEES: &[usize] = &[0usize, 45usize];
const FN_83_GLOBALS: &[usize] = &[8usize];
const FN_83_CALLEES: &[usize] = &[0usize, 14usize, 13usize, 7usize];
const FN_84_GLOBALS: &[usize] = &[18usize, 15usize, 1usize];
const FN_84_CALLEES: &[usize] = &[0usize, 146usize, 156usize, 25usize];
const FN_85_CALLEES: &[usize] = &[0usize, 44usize];
const FN_86_CALLEES: &[usize] = &[0usize, 45usize];
const FN_87_GLOBALS: &[usize] = &[15usize];
const FN_87_CALLEES: &[usize] = &[0usize, 146usize, 26usize, 11usize, 8usize, 14usize, 0usize, 3usize];
const FN_88_GLOBALS: &[usize] = &[15usize, 18usize, 17usize];
const FN_88_CALLEES: &[usize] = &[0usize, 146usize];
const FN_89_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_89_CALLEES: &[usize] = &[0usize, 47usize, 44usize, 156usize];
const FN_90_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_90_CALLEES: &[usize] = &[0usize, 48usize, 45usize, 156usize];
const FN_91_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_91_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 156usize];
const FN_92_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize, 1usize];
const FN_92_CALLEES: &[usize] = &[0usize, 146usize, 156usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_93_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize];
const FN_93_CALLEES: &[usize] = &[0usize, 146usize, 156usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_94_CALLEES: &[usize] = &[0usize, 55usize, 14usize, 156usize, 44usize, 45usize];
const FN_95_CALLEES: &[usize] = &[0usize, 156usize];
const FN_96_CALLEES: &[usize] = &[0usize, 156usize];
const FN_97_CALLEES: &[usize] = &[0usize, 156usize];
const FN_98_CALLEES: &[usize] = &[0usize, 156usize];
const FN_99_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_99_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 19usize, 12usize];
const FN_100_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_100_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 143usize, 1usize, 2usize];
const FN_101_CALLEES: &[usize] = &[0usize, 13usize, 9usize];
const FN_102_CALLEES: &[usize] = &[0usize, 13usize, 10usize];
const FN_103_CALLEES: &[usize] = &[0usize, 13usize, 11usize];
const FN_104_GLOBALS: &[usize] = &[18usize];
const FN_104_CALLEES: &[usize] = &[0usize, 146usize];
const FN_105_CALLEES: &[usize] = &[0usize, 27usize];
const FN_106_CALLEES: &[usize] = &[0usize, 51usize];
const FN_107_CALLEES: &[usize] = &[0usize, 52usize];
const FN_108_CALLEES: &[usize] = &[0usize, 53usize];
const FN_109_CALLEES: &[usize] = &[0usize, 54usize];
const FN_110_CALLEES: &[usize] = &[0usize, 50usize, 55usize];
const FN_111_CALLEES: &[usize] = &[0usize, 55usize];
const FN_112_CALLEES: &[usize] = &[0usize, 56usize];
const FN_113_CALLEES: &[usize] = &[0usize, 60usize];
const FN_114_CALLEES: &[usize] = &[0usize, 61usize];
const FN_115_CALLEES: &[usize] = &[0usize, 2usize, 16usize, 5usize];
const FN_116_GLOBALS: &[usize] = &[20usize];
const FN_116_CALLEES: &[usize] = &[0usize, 34usize, 156usize];
const FN_117_CALLEES: &[usize] = &[0usize];
const FN_118_GLOBALS: &[usize] = &[20usize];
const FN_118_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 156usize];
const FN_119_GLOBALS: &[usize] = &[20usize];
const FN_119_CALLEES: &[usize] = &[0usize, 156usize];
const FN_120_CALLEES: &[usize] = &[0usize, 36usize];
const FN_121_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 156usize, 71usize];
const FN_122_CALLEES: &[usize] = &[0usize, 26usize, 38usize, 14usize, 71usize];
const FN_123_CALLEES: &[usize] = &[0usize, 4usize, 71usize, 1usize];
const FN_124_CALLEES: &[usize] = &[0usize, 5usize];
const FN_125_GLOBALS: &[usize] = &[8usize];
const FN_125_CALLEES: &[usize] = &[0usize, 156usize, 16usize, 1usize, 0usize];
const FN_126_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 156usize, 41usize];
const FN_127_GLOBALS: &[usize] = &[15usize, 1usize, 18usize];
const FN_127_CALLEES: &[usize] = &[0usize, 41usize, 156usize, 0usize, 142usize, 18usize, 27usize];
const FN_128_GLOBALS: &[usize] = &[1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 42usize, 156usize, 2usize];
const FN_129_GLOBALS: &[usize] = &[1usize];
const FN_129_CALLEES: &[usize] = &[0usize, 42usize, 156usize, 3usize];
const FN_130_GLOBALS: &[usize] = &[1usize];
const FN_130_CALLEES: &[usize] = &[0usize, 42usize, 156usize, 4usize];
const FN_131_GLOBALS: &[usize] = &[1usize];
const FN_131_CALLEES: &[usize] = &[0usize, 43usize, 156usize, 20usize];
const FN_132_GLOBALS: &[usize] = &[1usize];
const FN_132_CALLEES: &[usize] = &[0usize, 43usize, 156usize, 21usize];
const FN_133_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 17usize, 1usize, 8usize, 0usize, 0usize, 1usize, 158usize, 71usize];
const FN_134_CALLEES: &[usize] = &[0usize, 2usize, 16usize];
const FN_135_CALLEES: &[usize] = &[0usize, 73usize, 159usize];
const FN_136_CALLEES: &[usize] = &[0usize, 147usize];
const FN_137_CALLEES: &[usize] = &[0usize, 147usize];
const FN_138_CALLEES: &[usize] = &[0usize, 74usize];
const FN_139_CALLEES: &[usize] = &[0usize, 74usize];
const FN_140_CALLEES: &[usize] = &[0usize, 74usize];
const FN_141_CALLEES: &[usize] = &[0usize, 74usize];
const FN_142_GLOBALS: &[usize] = &[20usize];
const FN_142_CALLEES: &[usize] = &[0usize, 35usize, 156usize];
const FN_143_CALLEES: &[usize] = &[0usize, 156usize];
const FN_144_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 16usize, 8usize, 1usize, 0usize, 158usize];
const FN_145_CALLEES: &[usize] = &[0usize, 12usize, 16usize, 1usize, 2usize, 8usize, 1usize, 158usize, 34usize];
const FN_146_CALLEES: &[usize] = &[0usize, 156usize, 1usize, 18usize, 16usize, 17usize, 0usize, 8usize, 0usize, 0usize, 158usize, 34usize];
const FN_147_GLOBALS: &[usize] = &[20usize];
const FN_147_CALLEES: &[usize] = &[0usize, 81usize, 71usize, 73usize, 82usize];
const FN_148_CALLEES: &[usize] = &[0usize, 49usize, 84usize];
const FN_149_CALLEES: &[usize] = &[0usize, 83usize, 71usize];
const FN_150_CALLEES: &[usize] = &[0usize, 17usize, 2usize, 16usize];
const FN_151_CALLEES: &[usize] = &[0usize, 73usize, 156usize, 16usize, 18usize, 2usize, 1usize, 8usize, 0usize, 158usize, 34usize, 1usize, 143usize, 0usize, 0usize, 149usize, 17usize, 150usize, 87usize];
const FN_152_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_152_CALLEES: &[usize] = &[0usize, 35usize, 156usize, 88usize, 71usize];
const FN_153_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_153_CALLEES: &[usize] = &[0usize, 35usize, 156usize, 88usize, 71usize];
const FN_154_CALLEES: &[usize] = &[0usize, 90usize, 50usize, 84usize, 156usize];
const FN_155_CALLEES: &[usize] = &[0usize, 88usize, 71usize];
const FN_156_CALLEES: &[usize] = &[0usize];
const FN_157_CALLEES: &[usize] = &[0usize];
const FN_158_CALLEES: &[usize] = &[0usize];
const FN_159_CALLEES: &[usize] = &[0usize];
const FN_160_CALLEES: &[usize] = &[0usize, 35usize];
const FN_161_CALLEES: &[usize] = &[0usize, 89usize];
const FN_162_CALLEES: &[usize] = &[0usize, 90usize];
const FN_163_CALLEES: &[usize] = &[0usize, 90usize];
const FN_164_CALLEES: &[usize] = &[0usize, 91usize];
const FN_165_CALLEES: &[usize] = &[0usize, 156usize];
const FN_166_CALLEES: &[usize] = &[0usize, 156usize];
const FN_167_CALLEES: &[usize] = &[0usize, 0usize];
const FN_168_CALLEES: &[usize] = &[0usize, 1usize, 156usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 156usize];
const FN_170_CALLEES: &[usize] = &[0usize, 156usize];
const FN_171_CALLEES: &[usize] = &[0usize, 54usize];
const FN_172_CALLEES: &[usize] = &[0usize];
const FN_173_GLOBALS: &[usize] = &[23usize];
const FN_173_CALLEES: &[usize] = &[0usize, 58usize, 2usize, 8usize];
const FN_174_CALLEES: &[usize] = &[0usize];
const FN_175_GLOBALS: &[usize] = &[23usize];
const FN_175_CALLEES: &[usize] = &[0usize, 60usize, 2usize, 8usize];
const FN_176_CALLEES: &[usize] = &[0usize, 53usize, 9usize, 143usize, 144usize, 1usize];
const FN_177_CALLEES: &[usize] = &[0usize, 9usize, 2usize, 151usize, 0usize, 143usize, 144usize, 53usize, 9usize, 20usize, 160usize, 152usize];
const FN_178_CALLEES: &[usize] = &[0usize, 1usize, 7usize, 0usize, 158usize];
const FN_179_CALLEES: &[usize] = &[0usize, 7usize, 9usize, 2usize, 0usize, 0usize, 158usize];
const FN_180_CALLEES: &[usize] = &[0usize, 3usize, 156usize, 19usize, 153usize, 1usize, 154usize, 155usize, 156usize, 0usize, 19usize, 17usize, 151usize, 144usize, 2usize, 52usize, 1usize];
const FN_181_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 19usize, 153usize, 156usize, 3usize, 157usize, 158usize, 155usize, 1usize, 0usize, 158usize];
const FN_182_CALLEES: &[usize] = &[0usize, 59usize, 54usize, 156usize];
const FN_183_CALLEES: &[usize] = &[0usize, 65usize, 54usize, 156usize];
const FN_184_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 19usize, 56usize, 59usize, 60usize, 158usize];
const FN_185_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 59usize, 158usize];
const FN_186_GLOBALS: &[usize] = &[8usize];
const FN_186_CALLEES: &[usize] = &[0usize, 142usize, 54usize, 55usize, 156usize, 13usize, 3usize, 12usize, 8usize, 144usize, 1usize, 20usize, 2usize, 17usize, 158usize];
const FN_187_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_188_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_189_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 54usize, 3usize, 6usize, 4usize, 19usize, 156usize, 144usize, 152usize, 2usize, 158usize];
const FN_190_CALLEES: &[usize] = &[0usize, 59usize];
const FN_191_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 1usize];
const FN_192_CALLEES: &[usize] = &[0usize, 20usize, 68usize, 0usize];
const FN_193_CALLEES: &[usize] = &[0usize, 3usize, 156usize, 20usize, 59usize, 1usize];
const FN_194_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 156usize, 7usize, 1usize, 158usize, 9usize, 2usize];
const FN_195_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 156usize, 20usize, 59usize, 13usize, 158usize, 3usize];
const FN_196_CALLEES: &[usize] = &[0usize, 1usize, 156usize, 20usize, 59usize, 60usize, 61usize, 7usize, 158usize, 143usize, 160usize, 2usize];
const FN_197_GLOBALS: &[usize] = &[8usize];
const FN_197_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 156usize, 19usize, 0usize, 17usize];
const FN_198_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 156usize, 1usize, 5usize, 69usize, 7usize, 158usize, 143usize, 160usize, 152usize, 156usize, 2usize];
const FN_199_CALLEES: &[usize] = &[0usize, 19usize, 153usize, 154usize, 155usize, 156usize];
const FN_200_CALLEES: &[usize] = &[0usize, 156usize, 6usize, 159usize, 160usize, 7usize, 19usize, 5usize, 0usize, 158usize];
const FN_201_CALLEES: &[usize] = &[0usize, 53usize];
const FN_202_CALLEES: &[usize] = &[0usize, 20usize, 156usize, 3usize];
const FN_203_CALLEES: &[usize] = &[0usize, 7usize, 156usize];
const FN_204_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 20usize, 3usize, 1usize, 158usize, 2usize, 7usize, 161usize];
const FN_205_CALLEES: &[usize] = &[0usize, 156usize, 2usize, 0usize, 1usize, 13usize, 4usize, 20usize, 158usize];
const FN_206_CALLEES: &[usize] = &[0usize, 52usize];
const FN_207_CALLEES: &[usize] = &[0usize, 157usize, 158usize, 154usize];
const FN_208_GLOBALS: &[usize] = &[207usize, 213usize, 48usize, 51usize, 54usize, 56usize, 61usize, 62usize, 64usize, 65usize, 377usize, 75usize, 77usize, 81usize, 96usize, 97usize, 103usize, 104usize, 122usize, 123usize, 125usize, 144usize, 145usize, 170usize, 176usize, 198usize, 268usize];
const FN_208_CALLEES: &[usize] = &[0usize, 59usize];
const FN_209_CALLEES: &[usize] = &[0usize];
const FN_210_GLOBALS: &[usize] = &[144usize, 146usize, 170usize, 206usize];
const FN_210_CALLEES: &[usize] = &[0usize, 59usize];
const FN_211_GLOBALS: &[usize] = &[284usize, 318usize, 349usize, 354usize, 363usize];
const FN_211_CALLEES: &[usize] = &[0usize, 59usize];
const FN_212_GLOBALS: &[usize] = &[250usize, 267usize, 280usize, 283usize, 321usize, 344usize, 356usize, 362usize, 366usize, 371usize, 55usize, 60usize, 200usize, 51usize];
const FN_212_CALLEES: &[usize] = &[0usize, 59usize];
const FN_213_CALLEES: &[usize] = &[0usize];
const FN_214_GLOBALS: &[usize] = &[381usize, 382usize, 383usize];
const FN_214_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 3usize];
const FN_215_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 77usize, 2usize, 3usize, 79usize, 108usize, 158usize];
const FN_216_CALLEES: &[usize] = &[0usize, 160usize, 156usize];
const FN_217_CALLEES: &[usize] = &[0usize, 156usize, 149usize];
const FN_218_GLOBALS: &[usize] = &[34usize, 30usize, 31usize];
const FN_218_CALLEES: &[usize] = &[0usize, 59usize];
const FN_219_GLOBALS: &[usize] = &[36usize];
const FN_219_CALLEES: &[usize] = &[0usize, 2usize, 156usize, 1usize, 20usize, 59usize];
const FN_220_GLOBALS: &[usize] = &[47usize, 35usize];
const FN_220_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 1usize, 1usize, 8usize];
const FN_221_GLOBALS: &[usize] = &[47usize, 5usize, 35usize, 36usize];
const FN_221_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 59usize, 1usize, 156usize, 3usize, 2usize, 7usize, 4usize, 158usize];
const FN_222_GLOBALS: &[usize] = &[47usize, 35usize, 36usize];
const FN_222_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 59usize, 1usize, 3usize, 2usize, 7usize, 4usize, 158usize];
const FN_223_GLOBALS: &[usize] = &[47usize, 35usize];
const FN_223_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 59usize, 1usize, 7usize, 3usize, 8usize, 156usize, 158usize];
const FN_224_CALLEES: &[usize] = &[0usize, 20usize, 1usize, 13usize, 4usize, 158usize];
const FN_225_CALLEES: &[usize] = &[0usize, 83usize, 13usize, 2usize, 1usize, 3usize, 158usize, 1usize, 7usize, 163usize, 156usize];
const FN_226_CALLEES: &[usize] = &[0usize, 104usize];
const FN_227_CALLEES: &[usize] = &[0usize];
const FN_228_GLOBALS: &[usize] = &[5usize];
const FN_228_CALLEES: &[usize] = &[0usize, 63usize, 161usize, 64usize, 156usize, 81usize];
const FN_229_CALLEES: &[usize] = &[0usize, 161usize];
const FN_230_GLOBALS: &[usize] = &[36usize, 47usize, 35usize, 34usize];
const FN_230_CALLEES: &[usize] = &[0usize, 156usize, 1usize, 20usize, 59usize, 1usize, 80usize, 0usize, 0usize, 2usize];
const FN_231_CALLEES: &[usize] = &[0usize, 71usize, 156usize, 3usize, 3usize, 7usize];
const FN_232_CALLEES: &[usize] = &[0usize, 71usize, 156usize, 3usize];
const FN_233_CALLEES: &[usize] = &[0usize, 87usize, 156usize];
const FN_234_CALLEES: &[usize] = &[0usize, 87usize, 156usize];
const FN_235_CALLEES: &[usize] = &[0usize, 87usize, 156usize];
const FN_236_CALLEES: &[usize] = &[0usize, 87usize, 156usize];
const FN_237_CALLEES: &[usize] = &[0usize, 42usize, 72usize, 156usize];
const FN_238_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 72usize];
const FN_239_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 13usize, 72usize];
const FN_240_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 6usize, 72usize];
const FN_241_CALLEES: &[usize] = &[0usize, 156usize, 7usize, 71usize, 2usize, 4usize, 7usize, 15usize, 13usize];
const FN_242_CALLEES: &[usize] = &[0usize, 156usize, 7usize, 71usize, 5usize, 3usize, 7usize, 3usize, 0usize, 8usize];
const FN_243_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 156usize, 3usize, 158usize];
const FN_244_CALLEES: &[usize] = &[0usize, 156usize, 142usize, 72usize, 13usize, 4usize, 28usize, 6usize, 3usize, 27usize, 158usize, 97usize];
const FN_245_CALLEES: &[usize] = &[0usize, 156usize, 72usize, 13usize, 0usize, 3usize, 158usize, 97usize];
const FN_246_CALLEES: &[usize] = &[0usize, 7usize, 156usize, 71usize, 142usize, 9usize, 4usize, 3usize];
const FN_247_CALLEES: &[usize] = &[0usize, 84usize, 100usize];
const FN_248_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 98usize, 164usize, 82usize];
const FN_249_CALLEES: &[usize] = &[0usize, 7usize, 156usize, 71usize, 142usize, 9usize, 4usize, 13usize, 72usize, 10usize, 0usize];
const FN_250_CALLEES: &[usize] = &[0usize, 84usize, 103usize];
const FN_251_CALLEES: &[usize] = &[0usize, 87usize, 156usize, 99usize, 164usize, 0usize, 98usize, 82usize];
const FN_252_CALLEES: &[usize] = &[0usize, 156usize];
const FN_253_CALLEES: &[usize] = &[0usize];
const FN_254_CALLEES: &[usize] = &[0usize];
const FN_255_CALLEES: &[usize] = &[0usize, 63usize];
const FN_256_CALLEES: &[usize] = &[0usize, 64usize, 156usize];
const FN_257_CALLEES: &[usize] = &[0usize, 156usize, 110usize];
const FN_258_CALLEES: &[usize] = &[0usize, 156usize, 104usize];
const FN_259_CALLEES: &[usize] = &[0usize, 156usize, 7usize, 5usize, 20usize, 1usize, 158usize];
const FN_260_CALLEES: &[usize] = &[0usize, 20usize, 156usize];
const FN_261_CALLEES: &[usize] = &[0usize, 19usize, 156usize];
const FN_262_CALLEES: &[usize] = &[0usize, 13usize, 94usize, 3usize, 158usize];
const FN_263_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 162usize];
const FN_264_CALLEES: &[usize] = &[0usize, 1usize, 155usize];
const FN_265_CALLEES: &[usize] = &[0usize, 142usize];
const FN_266_CALLEES: &[usize] = &[0usize, 113usize, 13usize, 4usize, 3usize, 158usize];
const FN_267_CALLEES: &[usize] = &[0usize, 162usize];
const FN_268_CALLEES: &[usize] = &[0usize, 112usize];
const FN_269_GLOBALS: &[usize] = &[385usize, 386usize];
const FN_269_CALLEES: &[usize] = &[0usize, 5usize, 3usize];
const FN_270_CALLEES: &[usize] = &[0usize, 156usize, 142usize, 7usize, 4usize, 28usize, 4usize, 2usize, 27usize, 158usize, 1usize];
const FN_271_CALLEES: &[usize] = &[0usize, 71usize, 156usize, 5usize, 7usize, 2usize, 116usize, 5usize, 158usize, 7usize];
const FN_272_CALLEES: &[usize] = &[0usize, 71usize, 0usize];
const FN_273_CALLEES: &[usize] = &[0usize, 0usize];
const FN_274_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 3usize, 158usize];
const FN_275_CALLEES: &[usize] = &[0usize, 4usize, 20usize, 156usize, 113usize];
const FN_276_CALLEES: &[usize] = &[0usize, 4usize, 20usize, 156usize, 113usize, 13usize, 4usize, 3usize, 158usize, 1usize];
const FN_277_CALLEES: &[usize] = &[0usize, 116usize, 13usize, 4usize, 3usize, 158usize];
const FN_278_GLOBALS: &[usize] = &[24usize];
const FN_278_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 115usize];
const FN_279_GLOBALS: &[usize] = &[385usize, 386usize];
const FN_279_CALLEES: &[usize] = &[0usize, 71usize, 5usize, 3usize];
const FN_280_CALLEES: &[usize] = &[0usize, 1usize, 157usize, 158usize, 154usize];
const FN_281_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 156usize, 4usize, 4usize, 2usize, 158usize];
const FN_282_GLOBALS: &[usize] = &[115usize, 47usize, 116usize];
const FN_282_CALLEES: &[usize] = &[0usize, 114usize, 13usize, 3usize, 162usize, 158usize];
const FN_283_CALLEES: &[usize] = &[0usize, 156usize, 122usize];
const FN_284_GLOBALS: &[usize] = &[115usize];
const FN_284_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 162usize];
const FN_285_GLOBALS: &[usize] = &[41usize, 42usize];
const FN_285_CALLEES: &[usize] = &[0usize, 59usize];
const FN_286_GLOBALS: &[usize] = &[44usize, 45usize];
const FN_286_CALLEES: &[usize] = &[0usize, 59usize];
const FN_287_GLOBALS: &[usize] = &[41usize, 42usize, 44usize, 45usize, 47usize, 268usize];
const FN_287_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_288_CALLEES: &[usize] = &[0usize, 2usize, 7usize, 156usize];
const FN_289_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 156usize, 4usize, 4usize, 2usize, 158usize, 1usize, 154usize, 6usize, 112usize, 105usize];
const FN_290_GLOBALS: &[usize] = &[51usize, 53usize, 55usize, 52usize, 268usize, 47usize];
const FN_290_CALLEES: &[usize] = &[0usize, 156usize, 159usize, 122usize, 0usize, 162usize, 4usize, 13usize, 3usize, 158usize];
const FN_291_GLOBALS: &[usize] = &[51usize, 47usize, 52usize];
const FN_291_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_292_GLOBALS: &[usize] = &[24usize, 388usize];
const FN_292_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 5usize];
const FN_293_GLOBALS: &[usize] = &[51usize, 53usize, 65usize, 47usize, 52usize];
const FN_293_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_294_CALLEES: &[usize] = &[0usize, 3usize, 73usize];
const FN_295_GLOBALS: &[usize] = &[24usize];
const FN_295_CALLEES: &[usize] = &[0usize, 59usize, 76usize];
const FN_296_GLOBALS: &[usize] = &[201usize, 47usize, 268usize, 35usize, 176usize];
const FN_296_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 162usize, 159usize, 122usize, 71usize, 115usize];
const FN_297_GLOBALS: &[usize] = &[212usize];
const FN_297_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 131usize];
const FN_298_GLOBALS: &[usize] = &[221usize, 250usize, 232usize, 269usize, 246usize, 252usize, 253usize, 259usize, 228usize, 229usize];
const FN_298_CALLEES: &[usize] = &[0usize, 127usize, 156usize, 0usize, 59usize];
const FN_299_GLOBALS: &[usize] = &[24usize, 207usize, 213usize];
const FN_299_CALLEES: &[usize] = &[0usize, 59usize];
const FN_300_GLOBALS: &[usize] = &[24usize, 51usize, 58usize, 47usize, 268usize, 35usize, 36usize, 41usize, 42usize, 44usize, 45usize];
const FN_300_CALLEES: &[usize] = &[0usize, 59usize, 0usize, 156usize, 0usize, 2usize, 162usize];
const FN_301_CALLEES: &[usize] = &[0usize, 3usize, 74usize];
const FN_302_GLOBALS: &[usize] = &[212usize, 122usize, 123usize, 213usize];
const FN_302_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_303_GLOBALS: &[usize] = &[24usize];
const FN_303_CALLEES: &[usize] = &[0usize, 59usize, 75usize];
const FN_304_GLOBALS: &[usize] = &[47usize, 268usize, 41usize, 42usize, 44usize, 45usize, 35usize, 36usize, 58usize, 59usize, 51usize, 52usize, 24usize, 26usize];
const FN_304_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 2usize, 0usize, 106usize, 61usize, 107usize];
const FN_305_CALLEES: &[usize] = &[0usize, 6usize, 156usize, 165usize];
const FN_306_GLOBALS: &[usize] = &[41usize, 42usize, 43usize, 44usize, 45usize, 46usize, 47usize];
const FN_306_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_307_GLOBALS: &[usize] = &[58usize, 47usize, 59usize];
const FN_307_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_308_GLOBALS: &[usize] = &[55usize];
const FN_308_CALLEES: &[usize] = &[0usize, 4usize, 162usize, 7usize, 71usize, 156usize, 4usize, 2usize, 4usize, 2usize, 158usize];
const FN_309_GLOBALS: &[usize] = &[47usize, 35usize, 36usize];
const FN_309_CALLEES: &[usize] = &[0usize, 13usize, 59usize, 3usize, 158usize];
const FN_310_GLOBALS: &[usize] = &[58usize, 53usize, 47usize, 54usize, 24usize, 59usize, 268usize];
const FN_310_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 122usize, 159usize, 61usize, 13usize, 3usize, 158usize];
const FN_311_GLOBALS: &[usize] = &[47usize, 268usize];
const FN_311_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_312_GLOBALS: &[usize] = &[384usize];
const FN_312_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 3usize, 158usize];
const FN_313_GLOBALS: &[usize] = &[35usize, 47usize, 176usize, 268usize, 160usize];
const FN_313_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 162usize, 3usize, 158usize];
const FN_314_GLOBALS: &[usize] = &[47usize, 268usize];
const FN_314_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 162usize];
const FN_315_CALLEES: &[usize] = &[0usize, 20usize, 156usize, 111usize];
const FN_316_CALLEES: &[usize] = &[0usize, 20usize, 156usize, 13usize, 4usize, 3usize, 158usize, 1usize];
const FN_317_CALLEES: &[usize] = &[0usize, 137usize, 3usize, 2usize, 156usize, 63usize, 86usize, 165usize, 122usize, 64usize, 124usize, 0usize];
const FN_318_GLOBALS: &[usize] = &[217usize, 201usize, 160usize, 81usize];
const FN_318_CALLEES: &[usize] = &[0usize, 156usize, 120usize, 0usize, 162usize, 122usize, 71usize];
const FN_319_GLOBALS: &[usize] = &[217usize, 177usize, 35usize, 47usize, 176usize, 160usize, 178usize, 81usize, 55usize];
const FN_319_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 72usize, 162usize, 158usize, 120usize, 156usize, 0usize, 4usize, 122usize];
const FN_320_GLOBALS: &[usize] = &[24usize, 47usize, 268usize, 176usize, 200usize, 41usize, 42usize, 44usize, 45usize, 58usize, 51usize, 53usize, 65usize, 75usize];
const FN_320_CALLEES: &[usize] = &[0usize, 119usize, 156usize, 13usize, 0usize, 59usize, 3usize, 118usize, 0usize, 154usize, 4usize, 3usize, 7usize, 4usize, 1usize, 158usize];
const FN_321_CALLEES: &[usize] = &[0usize, 121usize, 155usize, 156usize, 2usize];
const FN_322_GLOBALS: &[usize] = &[217usize, 177usize, 160usize, 178usize, 75usize, 76usize, 77usize];
const FN_322_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 3usize, 4usize, 158usize, 120usize, 0usize, 162usize, 159usize, 122usize, 71usize];
const FN_323_GLOBALS: &[usize] = &[217usize, 160usize, 75usize, 76usize, 177usize, 178usize, 77usize];
const FN_323_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 156usize, 1usize, 4usize, 158usize, 120usize, 0usize, 162usize, 122usize, 71usize, 159usize, 14usize];
const FN_324_GLOBALS: &[usize] = &[206usize];
const FN_324_CALLEES: &[usize] = &[0usize, 72usize, 156usize, 0usize];
const FN_325_CALLEES: &[usize] = &[0usize, 0usize, 156usize];
const FN_326_GLOBALS: &[usize] = &[144usize, 170usize];
const FN_326_CALLEES: &[usize] = &[0usize, 0usize, 156usize, 13usize, 72usize, 3usize, 158usize];
const FN_327_GLOBALS: &[usize] = &[146usize, 175usize];
const FN_327_CALLEES: &[usize] = &[0usize, 115usize, 121usize, 154usize, 156usize, 0usize, 162usize, 72usize, 0usize, 0usize];
const FN_328_CALLEES: &[usize] = &[0usize, 162usize, 156usize, 71usize, 13usize, 3usize, 21usize, 72usize, 2usize, 113usize, 114usize, 3usize, 2usize];
const FN_329_GLOBALS: &[usize] = &[384usize];
const FN_329_CALLEES: &[usize] = &[0usize, 13usize, 71usize, 3usize, 156usize, 21usize, 72usize, 2usize, 113usize, 114usize, 3usize, 2usize];
const FN_330_GLOBALS: &[usize] = &[171usize, 131usize, 174usize, 269usize];
const FN_330_CALLEES: &[usize] = &[0usize, 156usize, 3usize, 124usize, 71usize, 115usize, 121usize, 154usize, 140usize, 2usize, 135usize, 127usize, 0usize, 59usize];
const FN_331_GLOBALS: &[usize] = &[171usize, 131usize, 174usize];
const FN_331_CALLEES: &[usize] = &[0usize, 71usize, 113usize, 156usize, 114usize, 3usize, 124usize, 115usize, 15usize, 154usize];
const FN_332_CALLEES: &[usize] = &[0usize, 156usize, 6usize];
const FN_333_GLOBALS: &[usize] = &[212usize, 213usize];
const FN_333_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 7usize];
const FN_334_GLOBALS: &[usize] = &[47usize, 268usize, 35usize, 26usize, 58usize, 59usize, 24usize, 212usize, 51usize, 213usize, 52usize, 390usize, 385usize];
const FN_334_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 0usize, 59usize, 3usize, 73usize, 71usize, 0usize, 154usize, 4usize, 61usize, 74usize, 115usize, 1usize, 5usize, 2usize, 158usize];
const FN_335_CALLEES: &[usize] = &[0usize, 147usize, 156usize, 0usize];
const FN_336_CALLEES: &[usize] = &[0usize, 10usize, 149usize];
const FN_337_GLOBALS: &[usize] = &[47usize, 268usize, 35usize, 36usize, 26usize, 27usize, 58usize, 59usize, 24usize, 390usize, 385usize];
const FN_337_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 73usize, 61usize, 74usize, 71usize, 115usize, 5usize, 2usize];
const FN_338_GLOBALS: &[usize] = &[217usize, 177usize, 35usize, 47usize, 176usize, 160usize, 178usize];
const FN_338_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 72usize, 162usize, 158usize, 137usize, 63usize, 86usize, 156usize, 165usize, 122usize, 6usize, 64usize, 159usize, 70usize];
const FN_339_CALLEES: &[usize] = &[0usize, 155usize, 156usize, 64usize, 122usize];
const FN_340_CALLEES: &[usize] = &[0usize, 130usize, 149usize];
const FN_341_CALLEES: &[usize] = &[0usize, 9usize, 149usize];
const FN_342_CALLEES: &[usize] = &[0usize, 86usize, 156usize, 165usize, 122usize, 6usize, 64usize, 159usize, 70usize];
const FN_343_CALLEES: &[usize] = &[0usize, 156usize, 64usize, 122usize];
const FN_344_GLOBALS: &[usize] = &[55usize, 216usize, 201usize, 35usize, 47usize, 176usize, 268usize];
const FN_344_CALLEES: &[usize] = &[0usize, 102usize, 63usize, 156usize, 72usize, 13usize, 3usize, 162usize, 158usize, 7usize, 5usize, 130usize];
const FN_345_CALLEES: &[usize] = &[0usize, 138usize, 127usize, 156usize, 63usize, 9usize];
const FN_346_GLOBALS: &[usize] = &[170usize];
const FN_346_CALLEES: &[usize] = &[0usize, 72usize, 156usize, 0usize, 71usize, 115usize, 122usize, 154usize, 144usize, 120usize];
const FN_347_GLOBALS: &[usize] = &[134usize];
const FN_347_CALLEES: &[usize] = &[0usize, 3usize, 156usize, 71usize, 115usize, 122usize, 154usize, 144usize, 120usize];
const FN_348_GLOBALS: &[usize] = &[132usize];
const FN_348_CALLEES: &[usize] = &[0usize, 72usize, 3usize, 156usize, 71usize, 115usize, 122usize, 154usize, 121usize, 112usize];
const FN_349_GLOBALS: &[usize] = &[146usize];
const FN_349_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 71usize, 115usize, 11usize];
const FN_350_GLOBALS: &[usize] = &[47usize, 268usize, 24usize, 51usize, 52usize];
const FN_350_CALLEES: &[usize] = &[0usize, 119usize, 156usize, 13usize, 0usize, 59usize, 3usize, 118usize, 71usize, 113usize, 2usize, 154usize, 11usize, 4usize, 158usize];
const FN_351_GLOBALS: &[usize] = &[268usize, 47usize, 24usize, 53usize];
const FN_351_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 0usize, 59usize, 3usize, 61usize, 158usize];
const FN_352_GLOBALS: &[usize] = &[144usize, 153usize, 170usize, 187usize, 198usize, 205usize, 206usize, 221usize, 250usize, 232usize, 269usize, 235usize, 246usize, 252usize, 253usize, 259usize, 228usize, 229usize];
const FN_352_CALLEES: &[usize] = &[0usize, 71usize, 113usize, 156usize, 121usize, 155usize, 0usize, 59usize, 134usize, 129usize, 142usize, 143usize, 114usize, 13usize, 154usize, 14usize];
const FN_353_GLOBALS: &[usize] = &[47usize];
const FN_353_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_354_GLOBALS: &[usize] = &[47usize, 53usize, 54usize];
const FN_354_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_355_GLOBALS: &[usize] = &[24usize, 53usize];
const FN_355_CALLEES: &[usize] = &[0usize, 0usize, 156usize, 0usize, 61usize, 59usize, 0usize];
const FN_356_CALLEES: &[usize] = &[0usize, 0usize, 156usize, 0usize];
const FN_357_GLOBALS: &[usize] = &[176usize];
const FN_357_CALLEES: &[usize] = &[0usize, 71usize, 113usize, 59usize, 75usize, 156usize, 121usize, 155usize, 129usize, 142usize, 143usize, 130usize, 114usize, 2usize];
const FN_358_GLOBALS: &[usize] = &[145usize];
const FN_358_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 0usize, 71usize, 142usize, 3usize, 158usize];
const FN_359_GLOBALS: &[usize] = &[171usize];
const FN_359_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 156usize, 124usize, 71usize, 115usize, 122usize, 154usize, 0usize, 142usize, 3usize, 158usize];
const FN_360_GLOBALS: &[usize] = &[170usize, 144usize, 171usize];
const FN_360_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 123usize, 115usize, 114usize, 72usize, 0usize, 71usize, 122usize, 154usize, 0usize, 162usize, 124usize, 142usize, 3usize, 158usize];
const FN_361_GLOBALS: &[usize] = &[51usize];
const FN_361_CALLEES: &[usize] = &[0usize, 128usize, 154usize, 156usize, 155usize, 141usize, 64usize, 122usize, 138usize, 2usize, 135usize, 134usize, 136usize, 0usize, 162usize, 6usize];
const FN_362_CALLEES: &[usize] = &[0usize, 113usize, 156usize, 122usize, 126usize, 148usize, 155usize, 114usize, 15usize, 0usize];
const FN_363_GLOBALS: &[usize] = &[146usize, 175usize];
const FN_363_CALLEES: &[usize] = &[0usize, 113usize, 156usize, 122usize, 121usize, 154usize, 155usize, 0usize, 59usize, 114usize, 159usize, 126usize, 148usize, 2usize, 15usize, 0usize];
const FN_364_GLOBALS: &[usize] = &[355usize, 49usize, 50usize, 144usize, 153usize, 170usize, 187usize, 198usize, 205usize, 206usize];
const FN_364_CALLEES: &[usize] = &[0usize, 2usize, 156usize, 122usize, 0usize, 4usize, 159usize, 162usize, 118usize, 71usize, 122usize, 154usize, 129usize, 11usize, 121usize, 59usize, 134usize, 119usize, 2usize];
const FN_365_GLOBALS: &[usize] = &[201usize];
const FN_365_CALLEES: &[usize] = &[0usize, 127usize, 156usize, 159usize, 122usize, 0usize, 162usize, 71usize, 2usize, 4usize, 13usize, 3usize, 7usize, 4usize, 158usize, 12usize, 138usize];
const FN_366_GLOBALS: &[usize] = &[382usize, 383usize];
const FN_366_CALLEES: &[usize] = &[0usize, 156usize, 3usize, 5usize, 142usize, 0usize];
const FN_367_CALLEES: &[usize] = &[0usize, 1usize, 154usize];
const FN_368_GLOBALS: &[usize] = &[134usize];
const FN_368_CALLEES: &[usize] = &[0usize, 72usize, 3usize, 156usize, 71usize, 115usize, 122usize, 154usize, 144usize, 151usize];
const FN_369_GLOBALS: &[usize] = &[381usize, 146usize, 143usize, 168usize];
const FN_369_CALLEES: &[usize] = &[0usize, 71usize, 3usize, 156usize, 5usize, 150usize, 0usize, 115usize, 1usize, 135usize];
const FN_370_GLOBALS: &[usize] = &[216usize, 201usize, 35usize, 47usize, 176usize, 268usize];
const FN_370_CALLEES: &[usize] = &[0usize, 72usize, 13usize, 3usize, 162usize, 4usize, 158usize];
const FN_371_CALLEES: &[usize] = &[0usize, 115usize, 156usize, 159usize, 122usize, 146usize, 20usize, 4usize, 142usize];
const FN_372_CALLEES: &[usize] = &[0usize, 156usize];
const FN_373_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 3usize, 1usize, 158usize];
const FN_374_CALLEES: &[usize] = &[0usize, 0usize, 20usize, 156usize, 142usize];
const FN_375_CALLEES: &[usize] = &[0usize, 0usize, 20usize, 156usize, 142usize, 13usize, 4usize, 3usize, 158usize, 1usize];
const FN_376_GLOBALS: &[usize] = &[212usize, 221usize, 250usize, 232usize, 269usize, 235usize, 144usize, 153usize, 170usize, 198usize, 206usize, 51usize, 65usize];
const FN_376_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_377_GLOBALS: &[usize] = &[372usize, 373usize, 39usize, 40usize];
const FN_377_CALLEES: &[usize] = &[0usize, 156usize, 4usize, 12usize];
const FN_378_CALLEES: &[usize] = &[0usize, 72usize, 3usize, 156usize, 124usize, 71usize, 115usize, 1usize, 0usize, 154usize];
const FN_379_GLOBALS: &[usize] = &[381usize, 382usize, 383usize, 171usize, 129usize, 172usize, 173usize, 376usize];
const FN_379_CALLEES: &[usize] = &[0usize, 71usize, 3usize, 5usize, 156usize, 140usize, 125usize, 77usize, 2usize, 72usize, 4usize, 0usize, 113usize, 141usize];
const FN_380_GLOBALS: &[usize] = &[201usize, 381usize, 47usize, 268usize, 115usize, 116usize];
const FN_380_CALLEES: &[usize] = &[0usize, 2usize, 2usize, 156usize, 0usize, 162usize, 71usize, 4usize, 4usize, 13usize, 3usize, 7usize, 4usize, 158usize, 12usize, 59usize, 0usize, 114usize, 154usize, 12usize];
const FN_381_CALLEES: &[usize] = &[0usize, 122usize, 156usize, 155usize, 152usize, 13usize, 0usize, 154usize, 4usize, 158usize];
const FN_382_CALLEES: &[usize] = &[0usize, 108usize, 153usize, 107usize];
const FN_383_CALLEES: &[usize] = &[0usize, 110usize, 154usize, 109usize, 156usize];
const FN_384_CALLEES: &[usize] = &[156usize];
const FN_406_CALLEES: &[usize] = &[156usize];
const FN_407_CALLEES: &[usize] = &[156usize];
const FN_410_CALLEES: &[usize] = &[156usize];
const FN_413_CALLEES: &[usize] = &[148usize];
const FN_415_CALLEES: &[usize] = &[156usize];
const FN_418_CALLEES: &[usize] = &[156usize];
const FN_427_CALLEES: &[usize] = &[156usize];
const FN_428_CALLEES: &[usize] = &[156usize];
const FN_431_CALLEES: &[usize] = &[156usize];
const FN_433_CALLEES: &[usize] = &[156usize];
const FN_434_CALLEES: &[usize] = &[156usize];
const FN_436_CALLEES: &[usize] = &[156usize];
const FN_437_CALLEES: &[usize] = &[156usize];
const FN_438_CALLEES: &[usize] = &[162usize];
const FN_440_CALLEES: &[usize] = &[161usize];
const FN_441_CALLEES: &[usize] = &[156usize];
const FN_443_CALLEES: &[usize] = &[156usize];
const FN_447_CALLEES: &[usize] = &[0usize, 156usize, 155usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_6ba0432cd7cf, step: None, globals: FN_323_GLOBALS, callees: FN_323_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_dc61069ab2fe, step: None, globals: FN_352_GLOBALS, callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_5b29f72f59cd, step: Some(ctb_wasm_sub_85900_04292_1::ChunkFns::f_5b29f72f59cd_step), globals: FN_357_GLOBALS, callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_44293698fb63, step: None, globals: FN_360_GLOBALS, callees: FN_360_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_d517268cb3f2, step: None, globals: &[], callees: FN_378_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_991075b9937e, step: None, globals: &[], callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_612c7c601260, step: Some(ctb_wasm_sub_85900_04292_1::ChunkFns::f_612c7c601260_step), globals: FN_327_GLOBALS, callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_f22b62fd6d8e, step: None, globals: FN_358_GLOBALS, callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_b646317657ab, step: None, globals: FN_359_GLOBALS, callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_0ac5780a4512, step: None, globals: &[], callees: FN_375_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_dcfb91efad95, step: None, globals: &[], callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_4df58cab0814, step: Some(ctb_wasm_sub_85900_04292_1::ChunkFns::f_4df58cab0814_step), globals: FN_363_GLOBALS, callees: FN_363_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da2266d64bd1, step: None, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_bdfdb379f4f0, step: None, globals: FN_313_GLOBALS, callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_c905f2ea34aa, step: None, globals: FN_320_GLOBALS, callees: FN_320_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_b92acb3dceb9, step: None, globals: FN_326_GLOBALS, callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0f40f7ed4a49, step: None, globals: &[], callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_449026915b15, step: None, globals: FN_330_GLOBALS, callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_85ed755433d7, step: None, globals: FN_331_GLOBALS, callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_e5a38c894280, step: Some(ctb_wasm_sub_85900_04292_1::ChunkFns::f_e5a38c894280_step), globals: FN_344_GLOBALS, callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_3da758d6a373, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_3da758d6a373_step), globals: &[], callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_c0902ba29c11, step: None, globals: FN_348_GLOBALS, callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_c9b21b4e896d, step: None, globals: FN_349_GLOBALS, callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_4dc1fa60cdf9, step: None, globals: FN_350_GLOBALS, callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_e382a9ca6fc8, step: None, globals: FN_351_GLOBALS, callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_18e17033d154, step: None, globals: FN_361_GLOBALS, callees: FN_361_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_22ef41a91b2a, step: None, globals: FN_334_GLOBALS, callees: FN_334_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_30d1c4968c09, step: None, globals: FN_379_GLOBALS, callees: FN_379_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_5c635410bddb, step: None, globals: &[], callees: FN_381_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a7e73fa05f05, step: None, globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5c06f1814f81, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8ba6a77ef47c, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94_step), globals: FN_87_GLOBALS, callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5b9a8ea9dc49, step: None, globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_90_GLOBALS, callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_91_GLOBALS, callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4f67b78c75ce, step: None, globals: FN_92_GLOBALS, callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_59e94571c701, step: None, globals: FN_93_GLOBALS, callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7b2c35be9d49, step: None, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_74a9fa2bfe0a, step: None, globals: FN_99_GLOBALS, callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4fbf59feb15f, step: None, globals: FN_100_GLOBALS, callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd26bdb27e07, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2e4d9f5b106a, step: None, globals: FN_116_GLOBALS, callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705_step), globals: &[], callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_98dff3b8d075, step: None, globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6d4f85b73052, step: None, globals: &[], callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b877ff870bd7, step: None, globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c98619de64a4, step: None, globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_194959f8417c, step: None, globals: &[], callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_932fef2939d1, step: None, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_09800fe9ca29, step: None, globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5_step), globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67_step), globals: &[], callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b_step), globals: FN_147_GLOBALS, callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388_step), globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f_step), globals: &[], callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3d62550f8c7b, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_7b2673a6e437, step: None, globals: &[], callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_177e46f9a897, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9aaed9dd0ad1, step: None, globals: FN_153_GLOBALS, callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8f8506d6df3c, step: None, globals: &[], callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50_step), globals: &[], callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4d14c603695c, step: None, globals: &[], callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a_step), globals: &[], callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d1b11ed3f241, step: None, globals: &[], callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_8950e55cf334, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_04b5dc12a38b, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2e367e131bdc, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_6bee46ec6726, step: None, globals: FN_212_GLOBALS, callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_aec8a7332769, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_12070b02595d, step: None, globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2ffc4f64548a, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_fdd54a07dc94, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_cd08df52955e, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_d9a21be549c4, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_d9a21be549c4_step), globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_9f4c4c0374ea, step: None, globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_6bc112fd1abb, step: None, globals: &[], callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_0d972a01a64d, step: None, globals: FN_319_GLOBALS, callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b52072b004d7, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_b52072b004d7_step), globals: &[], callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_348f4f239ee8, step: None, globals: FN_322_GLOBALS, callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_3b8f06cfe4fe, step: None, globals: FN_324_GLOBALS, callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5ce2792a1f1f, step: None, globals: FN_329_GLOBALS, callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_c16f79ef7d64, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_c16f79ef7d64_step), globals: &[], callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_d3f25ae6c9ba, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_d3f25ae6c9ba_step), globals: &[], callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_b322c7d3ae59, step: None, globals: FN_338_GLOBALS, callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_08eeae167496, step: Some(ctb_wasm_sub_85899_99792_5::ChunkFns::f_08eeae167496_step), globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_332ff1f852b1, step: None, globals: &[], callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_774cb8cfe141, step: None, globals: FN_346_GLOBALS, callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_d2ff3bad6aab, step: None, globals: FN_347_GLOBALS, callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_fb1ad65b2f5b, step: None, globals: FN_364_GLOBALS, callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_aff5cf9b4f39, step: None, globals: FN_365_GLOBALS, callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_2a08715399ac, step: None, globals: FN_368_GLOBALS, callees: FN_368_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_ba1f6b22d37a, step: None, globals: FN_369_GLOBALS, callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_479644712411, step: None, globals: FN_370_GLOBALS, callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_991400c9c88c, step: None, globals: &[], callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_9817a965a0ec, step: None, globals: &[], callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_63ba69e7ea54, step: None, globals: &[], callees: FN_374_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_2cc3c6b43465, step: None, globals: FN_377_GLOBALS, callees: FN_377_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_413_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6b201c7793d9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0135d9aa351d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_05275c674cef, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_17e7d6020573, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ea9d9ce995ad, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d173a6c779a9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_21fc3127218b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_364f639db195, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_434_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_438_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_440_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_443_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3703e1ea6014, step: None, globals: &[], callees: FN_42_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_069bfa53719d, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_410_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_418_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_428_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_431_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_436_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_7c382c975385, step: None, globals: &[], callees: FN_316_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_589e8eed1433, step: Some(ctb_wasm_sub_85900_04292::ChunkFns::f_589e8eed1433_step), globals: FN_300_GLOBALS, callees: FN_300_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_bf8c929a0c0b, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_9213231b1a98, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_55ae44798bb7, step: None, globals: &[], callees: FN_315_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_00d25e39b88f, step: None, globals: FN_311_GLOBALS, callees: FN_311_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_76cbde9a8b23, step: None, globals: FN_353_GLOBALS, callees: FN_353_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_ece00e361bb4, step: None, globals: FN_354_GLOBALS, callees: FN_354_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_23dba6d7dd06, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f681612d625d, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_18::ChunkFns::f_a7d19e3810df, step: None, globals: FN_230_GLOBALS, callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_6cc2b20c847e, step: None, globals: FN_355_GLOBALS, callees: FN_355_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ca2f44c9c36d, step: None, globals: &[], callees: FN_356_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_406_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_433_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_437_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b7aa7a0cf1a, step: None, globals: &[], callees: FN_199_CALLEES },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8d2498732f32, step: None, globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a_step), globals: &[], callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_6b0b72a523bd, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_e9d910f2850b, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_af70e6f6b98e, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2bd2a6484e4c, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f05c740771f1, step: None, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_686b6e76d75b, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_18::ChunkFns::f_4479fda59898, step: None, globals: FN_219_GLOBALS, callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_779cd80c722b, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6a5b733dfe02, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_2e5391ad1289, step: None, globals: FN_290_GLOBALS, callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_f45c77f4909a, step: None, globals: FN_296_GLOBALS, callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_2a2b0cd219a0, step: None, globals: FN_310_GLOBALS, callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_499785e7ae25, step: None, globals: FN_314_GLOBALS, callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_8508f495a593, step: None, globals: FN_333_GLOBALS, callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_415_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_051d0f6d698c, step: None, globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_dac8c097eb6b, step: None, globals: FN_287_GLOBALS, callees: FN_287_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_91724bba92b0, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8784b6b05afe, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3de003086be6, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ad3879a41b90, step: None, globals: FN_68_GLOBALS, callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ba147d615bd8, step: None, globals: FN_69_GLOBALS, callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_70_GLOBALS, callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_71_GLOBALS, callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_72_GLOBALS, callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074_step), globals: FN_82_GLOBALS, callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8_step), globals: FN_83_GLOBALS, callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5d1809e7ac76, step: None, globals: FN_84_GLOBALS, callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5065397f1541, step: None, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3739361f4d86, step: None, globals: &[], callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8450c6613461, step: None, globals: &[], callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d665406e3926, step: None, globals: &[], callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bb49ba0df57a, step: None, globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8_step), globals: &[], callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab_step), globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64_step), globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e8d866d5258f, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_425cd097561c, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7_step), globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1_step), globals: FN_130_GLOBALS, callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_131_GLOBALS, callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_132_GLOBALS, callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c36970612d37, step: None, globals: FN_142_GLOBALS, callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0ad35ae415c3, step: None, globals: &[], callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e35c60480e6f, step: None, globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311_step), globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0f10e0a30bb9, step: None, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae102363b7e9, step: None, globals: FN_173_GLOBALS, callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_57f7b3f30fad, step: None, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_917f968a4d01, step: None, globals: FN_175_GLOBALS, callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_afc9c260653b, step: None, globals: &[], callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ecbcd2f7b6b1, step: None, globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f951fcb23ee0, step: None, globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_fb3aea01b1b3, step: None, globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4c16c9740699, step: None, globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_01311bf54532, step: None, globals: &[], callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_75975c09d77c, step: None, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_353248f84b3c, step: None, globals: FN_197_GLOBALS, callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_97575159cb9b, step: None, globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_c1d1e315a1d9, step: None, globals: FN_208_GLOBALS, callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_015f9073be43, step: None, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_ff8cce07e6e3, step: None, globals: FN_210_GLOBALS, callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_92defd2c8a24, step: None, globals: FN_211_GLOBALS, callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_2c4dd4deba78, step: None, globals: FN_214_GLOBALS, callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_a633aa78ba0f, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5c11e72c9404, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_18::ChunkFns::f_02c14a525d55, step: None, globals: FN_218_GLOBALS, callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_18::ChunkFns::f_2346723b447d, step: None, globals: FN_221_GLOBALS, callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_18::ChunkFns::f_30baa171d09b, step: None, globals: FN_222_GLOBALS, callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_18::ChunkFns::f_57f81e354adb, step: None, globals: FN_223_GLOBALS, callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4c7e2ea3afe7, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_4c7e2ea3afe7_step), globals: FN_228_GLOBALS, callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_c675129cb49a, step: None, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2cbd5487bc41, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_d80fdede095e, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_d80fdede095e_step), globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_277cb44041a6, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_946613f73e82, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b9ce76c70f81, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_78b7f76e460f, step: None, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_14486b61afd1, step: None, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_624323577f60, step: None, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_69a671db8554, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0183d77b7d63, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0183d77b7d63_step), globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6d0e7c9d7845, step: None, globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0a9a4785c60a, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0a9a4785c60a_step), globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ef8b50543f8d, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_ef8b50543f8d_step), globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5d83dd576e51, step: None, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_674b7c311096, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_674b7c311096_step), globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_39e42491238e, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_32eeb58b33eb, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_32eeb58b33eb_step), globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_ff549a208b37, step: None, globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_47accd0da995, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4907ab3a3b02, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_4907ab3a3b02_step), globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4907ab3a3b02, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_4907ab3a3b02_step), globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6475fa024a46, step: None, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_13380c453510, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_68399f191b75, step: None, globals: FN_269_GLOBALS, callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_b929a22c04da, step: None, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_82f74da807e0, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_82f74da807e0_step), globals: &[], callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_39a5a4c96503, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_39a5a4c96503_step), globals: FN_278_GLOBALS, callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_b79fbdbb0255, step: None, globals: FN_279_GLOBALS, callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_aad5346ca32a, step: None, globals: &[], callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_c5cf3b94cb66, step: None, globals: &[], callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_e5b26d426dbc, step: None, globals: FN_282_GLOBALS, callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_13f1e942dbfa, step: None, globals: &[], callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_0896555f96e7, step: None, globals: FN_284_GLOBALS, callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_d48593e491cb, step: None, globals: FN_285_GLOBALS, callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_d48593e491cb, step: None, globals: FN_286_GLOBALS, callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4f7eecfe58d8, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_ebe895c80e09, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_955d96cdd7c8, step: None, globals: FN_291_GLOBALS, callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_98d4f7574afc, step: None, globals: FN_292_GLOBALS, callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_e229e76db7ae, step: None, globals: FN_293_GLOBALS, callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d_step), globals: &[], callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db_step), globals: FN_295_GLOBALS, callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_ec47cfe5c291, step: Some(ctb_wasm_sub_85900_04292::ChunkFns::f_ec47cfe5c291_step), globals: FN_297_GLOBALS, callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_d1715351e030, step: None, globals: FN_298_GLOBALS, callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_35e5a0863ba9, step: None, globals: FN_299_GLOBALS, callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d_step), globals: &[], callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_0b4bb018ead0, step: None, globals: FN_302_GLOBALS, callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db_step), globals: FN_303_GLOBALS, callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_be1ad7e373d1, step: None, globals: FN_304_GLOBALS, callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_766c7cced40b, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_5366ab87db95, step: None, globals: FN_306_GLOBALS, callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_51fd3caf619d, step: None, globals: FN_307_GLOBALS, callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_b082e27d0deb, step: None, globals: FN_308_GLOBALS, callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_d281692b140c, step: None, globals: FN_309_GLOBALS, callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_c322004ea546, step: None, globals: FN_318_GLOBALS, callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_597424b3b38b, step: None, globals: FN_337_GLOBALS, callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_41a17872f38f, step: None, globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_da4d734404c1, step: None, globals: &[], callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_b1fe8061a79c, step: None, globals: FN_366_GLOBALS, callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_a22b85ae0512, step: None, globals: &[], callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_df9d62c189a7, step: None, globals: FN_376_GLOBALS, callees: FN_376_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_1ed7bf238785, step: None, globals: FN_380_GLOBALS, callees: FN_380_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_76a9d0cc32a1, step: Some(ctb_wasm_sub_85900_04292::ChunkFns::f_76a9d0cc32a1_step), globals: &[], callees: FN_382_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_774b4930254a, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_774b4930254a_step), globals: &[], callees: FN_383_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_441_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_18::ChunkFns::f_8eedf44d32e7, step: None, globals: FN_220_GLOBALS, callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_56e04e8bb4be, step: None, globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_2db8e1ab4828, step: None, globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_165_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e02f22d19586, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_edef68562519, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1cb2594471c2, step: None, globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7_step), globals: &[], callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9_step), globals: &[], callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_384_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_407_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_427_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_ddef7396f086, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_ef50be3052ea, step: None, globals: FN_312_GLOBALS, callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_8d196c50ff40, step: None, globals: &[], callees: FN_373_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_447_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85900_04292::ChunkFns::f_b4c4200ad510, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i64_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I64_RET_I32,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i64_ret_i32: BOUND_SIG_P_I32_I32_I64_RET_I32,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i64_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_RET_I64,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I64_I32_RET_I64,
    sig_p_i32_i64_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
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
    (2228243u128, [0x6e, 0xd8, 0xc1, 0x91, 0x69, 0xee, 0x7b, 0x88, 0xe5, 0x38, 0xfc, 0xba, 0xb1, 0x88, 0xea, 0x4c, 0x39, 0x5f, 0x6e, 0x41, 0xa6, 0xc8, 0x2a, 0x34, 0x55, 0x40, 0x6d, 0xc3, 0x2e, 0xc9, 0x8f, 0xe8]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85900_04292/f19@l8590034874",
    accounting_version: 2u32,
    wasm_sha256: [0x4c, 0x0f, 0xfa, 0x6e, 0x86, 0x8e, 0x55, 0x2d, 0x3e, 0xdb, 0x37, 0x80, 0xd2, 0x3c, 0xb8, 0x80, 0x66, 0xe9, 0xf4, 0xe4, 0xeb, 0x9d, 0x33, 0xbd, 0xaa, 0xe3, 0x94, 0x89, 0x01, 0xef, 0xe1, 0x1a],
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
    let g380: i32 = 0i32;
    let g381: i32 = 0i32;
    let g382: i32 = 0i32;
    let g383: i32 = 0i32;
    let g384: i32 = 0i32;
    let g385: i32 = 0i32;
    let g386: i32 = 0i32;
    let g387: i32 = 0i32;
    let g388: i32 = 0i32;
    let g389: i32 = 0i32;
    let g390: i32 = 0i32;
    let g391: i32 = 0i32;
    let g392: i32 = 0i32;
    let g393: i32 = 256i32;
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
    vm.heap_ptr = g393;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24, g25, g26, g27, g28, g29, g30, g31, g32, g33, g34, g35, g36, g37, g38, g39, g40, g41, g42, g43, g44, g45, g46, g47, g48, g49, g50, g51, g52, g53, g54, g55, g56, g57, g58, g59, g60, g61, g62, g63, g64, g65, g66, g67, g68, g69, g70, g71, g72, g73, g74, g75, g76, g77, g78, g79, g80, g81, g82, g83, g84, g85, g86, g87, g88, g89, g90, g91, g92, g93, g94, g95, g96, g97, g98, g99, g100, g101, g102, g103, g104, g105, g106, g107, g108, g109, g110, g111, g112, g113, g114, g115, g116, g117, g118, g119, g120, g121, g122, g123, g124, g125, g126, g127, g128, g129, g130, g131, g132, g133, g134, g135, g136, g137, g138, g139, g140, g141, g142, g143, g144, g145, g146, g147, g148, g149, g150, g151, g152, g153, g154, g155, g156, g157, g158, g159, g160, g161, g162, g163, g164, g165, g166, g167, g168, g169, g170, g171, g172, g173, g174, g175, g176, g177, g178, g179, g180, g181, g182, g183, g184, g185, g186, g187, g188, g189, g190, g191, g192, g193, g194, g195, g196, g197, g198, g199, g200, g201, g202, g203, g204, g205, g206, g207, g208, g209, g210, g211, g212, g213, g214, g215, g216, g217, g218, g219, g220, g221, g222, g223, g224, g225, g226, g227, g228, g229, g230, g231, g232, g233, g234, g235, g236, g237, g238, g239, g240, g241, g242, g243, g244, g245, g246, g247, g248, g249, g250, g251, g252, g253, g254, g255, g256, g257, g258, g259, g260, g261, g262, g263, g264, g265, g266, g267, g268, g269, g270, g271, g272, g273, g274, g275, g276, g277, g278, g279, g280, g281, g282, g283, g284, g285, g286, g287, g288, g289, g290, g291, g292, g293, g294, g295, g296, g297, g298, g299, g300, g301, g302, g303, g304, g305, g306, g307, g308, g309, g310, g311, g312, g313, g314, g315, g316, g317, g318, g319, g320, g321, g322, g323, g324, g325, g326, g327, g328, g329, g330, g331, g332, g333, g334, g335, g336, g337, g338, g339, g340, g341, g342, g343, g344, g345, g346, g347, g348, g349, g350, g351, g352, g353, g354, g355, g356, g357, g358, g359, g360, g361, g362, g363, g364, g365, g366, g367, g368, g369, g370, g371, g372, g373, g374, g375, g376, g377, g378, g379, g380, g381, g382, g383, g384, g385, g386, g387, g388, g389, g390, g391, g392];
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
            "__c_379" => self.vm.globals_i32.get(380usize).copied(),
            "__c_380" => self.vm.globals_i32.get(381usize).copied(),
            "__c_381" => self.vm.globals_i32.get(382usize).copied(),
            "__c_382" => self.vm.globals_i32.get(383usize).copied(),
            "__c_383" => self.vm.globals_i32.get(384usize).copied(),
            "__c_384" => self.vm.globals_i32.get(385usize).copied(),
            "__c_385" => self.vm.globals_i32.get(386usize).copied(),
            "__c_386" => self.vm.globals_i32.get(387usize).copied(),
            "__c_387" => self.vm.globals_i32.get(388usize).copied(),
            "__c_388" => self.vm.globals_i32.get(389usize).copied(),
            "__c_389" => self.vm.globals_i32.get(390usize).copied(),
            "__c_390" => self.vm.globals_i32.get(391usize).copied(),
            "__c_391" => self.vm.globals_i32.get(392usize).copied(),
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

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize, 32usize, 33usize, 34usize, 35usize, 36usize, 37usize, 38usize, 39usize, 40usize, 41usize, 42usize, 43usize, 44usize, 45usize, 46usize, 47usize, 48usize, 49usize, 50usize, 51usize, 52usize, 53usize, 54usize, 55usize, 56usize, 57usize, 58usize, 59usize, 60usize, 61usize, 62usize, 63usize, 64usize, 65usize, 66usize, 67usize, 68usize, 69usize, 70usize, 71usize, 72usize, 73usize, 74usize, 75usize, 76usize, 77usize, 78usize, 79usize, 80usize, 81usize, 82usize, 83usize, 84usize, 85usize, 86usize, 87usize, 88usize, 89usize, 90usize, 91usize, 92usize, 93usize, 94usize, 95usize, 96usize, 97usize, 98usize, 99usize, 100usize, 101usize, 102usize, 103usize, 104usize, 105usize, 106usize, 107usize, 108usize, 109usize, 110usize, 111usize, 112usize, 113usize, 114usize, 115usize, 116usize, 117usize, 118usize, 119usize, 120usize, 121usize, 122usize, 123usize, 124usize, 125usize, 126usize, 127usize, 128usize, 129usize, 130usize, 131usize, 132usize, 133usize, 134usize, 135usize, 136usize, 137usize, 138usize, 139usize, 140usize, 141usize, 142usize, 143usize, 144usize, 145usize, 146usize, 147usize, 148usize, 149usize, 150usize, 151usize, 152usize, 153usize, 154usize, 155usize, 156usize, 157usize, 158usize, 159usize, 160usize, 161usize, 162usize, 163usize, 164usize, 165usize, 166usize, 167usize, 168usize, 169usize, 170usize, 171usize, 172usize, 173usize, 174usize, 175usize, 176usize, 177usize, 178usize, 179usize, 180usize, 181usize, 182usize, 183usize, 184usize, 185usize, 186usize, 187usize, 188usize, 189usize, 190usize, 191usize, 192usize, 193usize, 194usize, 195usize, 196usize, 197usize, 198usize, 199usize, 200usize, 201usize, 202usize, 203usize, 204usize, 205usize, 206usize, 207usize, 208usize, 209usize, 210usize, 211usize, 212usize, 213usize, 214usize, 215usize, 216usize, 217usize, 218usize, 219usize, 220usize, 221usize, 222usize, 223usize, 224usize, 225usize, 226usize, 227usize, 228usize, 229usize, 230usize, 231usize, 232usize, 233usize, 234usize, 235usize, 236usize, 237usize, 238usize, 239usize, 240usize, 241usize, 242usize, 243usize, 244usize, 245usize, 246usize, 247usize, 248usize, 249usize, 250usize, 251usize, 252usize, 253usize, 254usize, 255usize, 256usize, 257usize, 258usize, 259usize, 260usize, 261usize, 262usize, 263usize, 264usize, 265usize, 266usize, 267usize, 268usize, 269usize, 270usize, 271usize, 272usize, 273usize, 274usize, 275usize, 276usize, 277usize, 278usize, 279usize, 280usize, 281usize, 282usize, 283usize, 284usize, 285usize, 286usize, 287usize, 288usize, 289usize, 290usize, 291usize, 292usize, 293usize, 294usize, 295usize, 296usize, 297usize, 298usize, 299usize, 300usize, 301usize, 302usize, 303usize, 304usize, 305usize, 306usize, 307usize, 308usize, 309usize, 310usize, 311usize, 312usize, 313usize, 314usize, 315usize, 316usize, 317usize, 318usize, 319usize, 320usize, 321usize, 322usize, 323usize, 324usize, 325usize, 326usize, 327usize, 328usize, 329usize, 330usize, 331usize, 332usize, 333usize, 334usize, 335usize, 336usize, 337usize, 338usize, 339usize, 340usize, 341usize, 342usize, 343usize, 344usize, 345usize, 346usize, 347usize, 348usize, 349usize, 350usize, 351usize, 352usize, 353usize, 354usize, 355usize, 356usize, 357usize, 358usize, 359usize, 360usize, 361usize, 362usize, 363usize, 364usize, 365usize, 366usize, 367usize, 368usize, 369usize, 370usize, 371usize, 372usize, 373usize, 374usize, 375usize, 376usize, 377usize, 378usize, 379usize, 380usize, 381usize, 382usize, 383usize, 384usize, 385usize, 386usize, 387usize, 388usize, 389usize, 390usize, 391usize, 392usize, 393usize];
const FN_0_CALLEES: &[usize] = &[156usize];
const FN_1_CALLEES: &[usize] = &[0usize, 156usize];
const FN_2_CALLEES: &[usize] = &[0usize, 156usize];
const FN_3_CALLEES: &[usize] = &[0usize, 156usize];
const FN_4_CALLEES: &[usize] = &[0usize, 156usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 156usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 8usize, 156usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 9usize, 156usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 156usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 10usize, 156usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 156usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 5usize, 156usize];
const FN_12_CALLEES: &[usize] = &[0usize, 142usize];
const FN_13_CALLEES: &[usize] = &[0usize, 142usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 156usize];
const FN_19_CALLEES: &[usize] = &[0usize, 156usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 156usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 156usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 142usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 156usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 156usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 156usize];
const FN_29_CALLEES: &[usize] = &[0usize, 156usize];
const FN_30_CALLEES: &[usize] = &[0usize, 156usize];
const FN_31_CALLEES: &[usize] = &[0usize, 156usize];
const FN_32_CALLEES: &[usize] = &[0usize, 156usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 143usize, 0usize, 156usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 143usize, 1usize, 156usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 156usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 156usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 143usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 143usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 144usize];
const FN_40_CALLEES: &[usize] = &[0usize, 144usize];
const FN_41_CALLEES: &[usize] = &[0usize, 144usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 143usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 156usize, 143usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 142usize, 156usize, 2usize, 157usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 145usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 156usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 156usize];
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
const FN_57_CALLEES: &[usize] = &[0usize, 156usize];
const FN_58_CALLEES: &[usize] = &[0usize, 156usize];
const FN_59_CALLEES: &[usize] = &[0usize, 0usize];
const FN_60_CALLEES: &[usize] = &[0usize];
const FN_61_CALLEES: &[usize] = &[0usize, 156usize];
const FN_62_CALLEES: &[usize] = &[0usize, 2usize];
const FN_63_CALLEES: &[usize] = &[0usize, 156usize];
const FN_64_CALLEES: &[usize] = &[0usize, 156usize];
const FN_65_CALLEES: &[usize] = &[0usize, 156usize];
const FN_66_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_66_CALLEES: &[usize] = &[0usize, 12usize, 156usize];
const FN_67_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_67_CALLEES: &[usize] = &[0usize, 14usize, 156usize, 13usize];
const FN_68_GLOBALS: &[usize] = &[1usize];
const FN_68_CALLEES: &[usize] = &[0usize, 156usize];
const FN_69_GLOBALS: &[usize] = &[1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 20usize, 156usize, 11usize];
const FN_70_GLOBALS: &[usize] = &[1usize];
const FN_70_CALLEES: &[usize] = &[0usize, 156usize];
const FN_71_GLOBALS: &[usize] = &[1usize];
const FN_71_CALLEES: &[usize] = &[0usize, 8usize, 156usize];
const FN_72_GLOBALS: &[usize] = &[1usize];
const FN_72_CALLEES: &[usize] = &[0usize, 9usize, 156usize];
const FN_73_CALLEES: &[usize] = &[0usize, 146usize];
const FN_74_CALLEES: &[usize] = &[0usize, 146usize];
const FN_75_CALLEES: &[usize] = &[0usize];
const FN_76_CALLEES: &[usize] = &[0usize, 40usize];
const FN_77_CALLEES: &[usize] = &[0usize, 40usize];
const FN_78_CALLEES: &[usize] = &[0usize, 40usize];
const FN_79_CALLEES: &[usize] = &[0usize, 13usize, 6usize, 12usize];
const FN_80_CALLEES: &[usize] = &[0usize, 13usize, 7usize, 12usize];
const FN_81_CALLEES: &[usize] = &[0usize, 13usize, 8usize, 12usize];
const FN_82_GLOBALS: &[usize] = &[15usize];
const FN_82_CALLEES: &[usize] = &[0usize, 45usize];
const FN_83_GLOBALS: &[usize] = &[8usize];
const FN_83_CALLEES: &[usize] = &[0usize, 14usize, 13usize, 7usize];
const FN_84_GLOBALS: &[usize] = &[18usize, 15usize, 1usize];
const FN_84_CALLEES: &[usize] = &[0usize, 146usize, 156usize, 25usize];
const FN_85_CALLEES: &[usize] = &[0usize, 44usize];
const FN_86_CALLEES: &[usize] = &[0usize, 45usize];
const FN_87_GLOBALS: &[usize] = &[15usize];
const FN_87_CALLEES: &[usize] = &[0usize, 146usize, 26usize, 11usize, 8usize, 14usize, 0usize, 3usize];
const FN_88_GLOBALS: &[usize] = &[15usize, 18usize, 17usize];
const FN_88_CALLEES: &[usize] = &[0usize, 146usize];
const FN_89_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_89_CALLEES: &[usize] = &[0usize, 47usize, 44usize, 156usize];
const FN_90_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_90_CALLEES: &[usize] = &[0usize, 48usize, 45usize, 156usize];
const FN_91_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_91_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 156usize];
const FN_92_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize, 1usize];
const FN_92_CALLEES: &[usize] = &[0usize, 146usize, 156usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_93_GLOBALS: &[usize] = &[15usize, 2usize, 18usize, 17usize];
const FN_93_CALLEES: &[usize] = &[0usize, 146usize, 156usize, 26usize, 26usize, 12usize, 14usize, 25usize];
const FN_94_CALLEES: &[usize] = &[0usize, 55usize, 14usize, 156usize, 44usize, 45usize];
const FN_95_CALLEES: &[usize] = &[0usize, 156usize];
const FN_96_CALLEES: &[usize] = &[0usize, 156usize];
const FN_97_CALLEES: &[usize] = &[0usize, 156usize];
const FN_98_CALLEES: &[usize] = &[0usize, 156usize];
const FN_99_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_99_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 19usize, 12usize];
const FN_100_GLOBALS: &[usize] = &[15usize, 1usize];
const FN_100_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 143usize, 1usize, 2usize];
const FN_101_CALLEES: &[usize] = &[0usize, 13usize, 9usize];
const FN_102_CALLEES: &[usize] = &[0usize, 13usize, 10usize];
const FN_103_CALLEES: &[usize] = &[0usize, 13usize, 11usize];
const FN_104_GLOBALS: &[usize] = &[18usize];
const FN_104_CALLEES: &[usize] = &[0usize, 146usize];
const FN_105_CALLEES: &[usize] = &[0usize, 27usize];
const FN_106_CALLEES: &[usize] = &[0usize, 51usize];
const FN_107_CALLEES: &[usize] = &[0usize, 52usize];
const FN_108_CALLEES: &[usize] = &[0usize, 53usize];
const FN_109_CALLEES: &[usize] = &[0usize, 54usize];
const FN_110_CALLEES: &[usize] = &[0usize, 50usize, 55usize];
const FN_111_CALLEES: &[usize] = &[0usize, 55usize];
const FN_112_CALLEES: &[usize] = &[0usize, 56usize];
const FN_113_CALLEES: &[usize] = &[0usize, 60usize];
const FN_114_CALLEES: &[usize] = &[0usize, 61usize];
const FN_115_CALLEES: &[usize] = &[0usize, 2usize, 16usize, 5usize];
const FN_116_GLOBALS: &[usize] = &[20usize];
const FN_116_CALLEES: &[usize] = &[0usize, 34usize, 156usize];
const FN_117_CALLEES: &[usize] = &[0usize];
const FN_118_GLOBALS: &[usize] = &[20usize];
const FN_118_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 156usize];
const FN_119_GLOBALS: &[usize] = &[20usize];
const FN_119_CALLEES: &[usize] = &[0usize, 156usize];
const FN_120_CALLEES: &[usize] = &[0usize, 36usize];
const FN_121_CALLEES: &[usize] = &[0usize, 8usize, 0usize, 156usize, 71usize];
const FN_122_CALLEES: &[usize] = &[0usize, 26usize, 38usize, 14usize, 71usize];
const FN_123_CALLEES: &[usize] = &[0usize, 4usize, 71usize, 1usize];
const FN_124_CALLEES: &[usize] = &[0usize, 5usize];
const FN_125_GLOBALS: &[usize] = &[8usize];
const FN_125_CALLEES: &[usize] = &[0usize, 156usize, 16usize, 1usize, 0usize];
const FN_126_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 156usize, 41usize];
const FN_127_GLOBALS: &[usize] = &[15usize, 1usize, 18usize];
const FN_127_CALLEES: &[usize] = &[0usize, 41usize, 156usize, 0usize, 142usize, 18usize, 27usize];
const FN_128_GLOBALS: &[usize] = &[1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 42usize, 156usize, 2usize];
const FN_129_GLOBALS: &[usize] = &[1usize];
const FN_129_CALLEES: &[usize] = &[0usize, 42usize, 156usize, 3usize];
const FN_130_GLOBALS: &[usize] = &[1usize];
const FN_130_CALLEES: &[usize] = &[0usize, 42usize, 156usize, 4usize];
const FN_131_GLOBALS: &[usize] = &[1usize];
const FN_131_CALLEES: &[usize] = &[0usize, 43usize, 156usize, 20usize];
const FN_132_GLOBALS: &[usize] = &[1usize];
const FN_132_CALLEES: &[usize] = &[0usize, 43usize, 156usize, 21usize];
const FN_133_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 17usize, 1usize, 8usize, 0usize, 0usize, 1usize, 158usize, 71usize];
const FN_134_CALLEES: &[usize] = &[0usize, 2usize, 16usize];
const FN_135_CALLEES: &[usize] = &[0usize, 73usize, 159usize];
const FN_136_CALLEES: &[usize] = &[0usize, 147usize];
const FN_137_CALLEES: &[usize] = &[0usize, 147usize];
const FN_138_CALLEES: &[usize] = &[0usize, 74usize];
const FN_139_CALLEES: &[usize] = &[0usize, 74usize];
const FN_140_CALLEES: &[usize] = &[0usize, 74usize];
const FN_141_CALLEES: &[usize] = &[0usize, 74usize];
const FN_142_GLOBALS: &[usize] = &[20usize];
const FN_142_CALLEES: &[usize] = &[0usize, 35usize, 156usize];
const FN_143_CALLEES: &[usize] = &[0usize, 156usize];
const FN_144_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 16usize, 8usize, 1usize, 0usize, 158usize];
const FN_145_CALLEES: &[usize] = &[0usize, 12usize, 16usize, 1usize, 2usize, 8usize, 1usize, 158usize, 34usize];
const FN_146_CALLEES: &[usize] = &[0usize, 156usize, 1usize, 18usize, 16usize, 17usize, 0usize, 8usize, 0usize, 0usize, 158usize, 34usize];
const FN_147_GLOBALS: &[usize] = &[20usize];
const FN_147_CALLEES: &[usize] = &[0usize, 81usize, 71usize, 73usize, 82usize];
const FN_148_CALLEES: &[usize] = &[0usize, 49usize, 84usize];
const FN_149_CALLEES: &[usize] = &[0usize, 83usize, 71usize];
const FN_150_CALLEES: &[usize] = &[0usize, 17usize, 2usize, 16usize];
const FN_151_CALLEES: &[usize] = &[0usize, 73usize, 156usize, 16usize, 18usize, 2usize, 1usize, 8usize, 0usize, 158usize, 34usize, 1usize, 143usize, 0usize, 0usize, 149usize, 17usize, 150usize, 87usize];
const FN_152_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_152_CALLEES: &[usize] = &[0usize, 35usize, 156usize, 88usize, 71usize];
const FN_153_GLOBALS: &[usize] = &[20usize, 2usize];
const FN_153_CALLEES: &[usize] = &[0usize, 35usize, 156usize, 88usize, 71usize];
const FN_154_CALLEES: &[usize] = &[0usize, 90usize, 50usize, 84usize, 156usize];
const FN_155_CALLEES: &[usize] = &[0usize, 88usize, 71usize];
const FN_156_CALLEES: &[usize] = &[0usize];
const FN_157_CALLEES: &[usize] = &[0usize];
const FN_158_CALLEES: &[usize] = &[0usize];
const FN_159_CALLEES: &[usize] = &[0usize];
const FN_160_CALLEES: &[usize] = &[0usize, 35usize];
const FN_161_CALLEES: &[usize] = &[0usize, 89usize];
const FN_162_CALLEES: &[usize] = &[0usize, 90usize];
const FN_163_CALLEES: &[usize] = &[0usize, 90usize];
const FN_164_CALLEES: &[usize] = &[0usize, 91usize];
const FN_165_CALLEES: &[usize] = &[0usize, 156usize];
const FN_166_CALLEES: &[usize] = &[0usize, 156usize];
const FN_167_CALLEES: &[usize] = &[0usize, 0usize];
const FN_168_CALLEES: &[usize] = &[0usize, 1usize, 156usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 156usize];
const FN_170_CALLEES: &[usize] = &[0usize, 156usize];
const FN_171_CALLEES: &[usize] = &[0usize, 54usize];
const FN_172_CALLEES: &[usize] = &[0usize];
const FN_173_GLOBALS: &[usize] = &[23usize];
const FN_173_CALLEES: &[usize] = &[0usize, 58usize, 2usize, 8usize];
const FN_174_CALLEES: &[usize] = &[0usize];
const FN_175_GLOBALS: &[usize] = &[23usize];
const FN_175_CALLEES: &[usize] = &[0usize, 60usize, 2usize, 8usize];
const FN_176_CALLEES: &[usize] = &[0usize, 53usize, 9usize, 143usize, 144usize, 1usize];
const FN_177_CALLEES: &[usize] = &[0usize, 9usize, 2usize, 151usize, 0usize, 143usize, 144usize, 53usize, 9usize, 20usize, 160usize, 152usize];
const FN_178_CALLEES: &[usize] = &[0usize, 1usize, 7usize, 0usize, 158usize];
const FN_179_CALLEES: &[usize] = &[0usize, 7usize, 9usize, 2usize, 0usize, 0usize, 158usize];
const FN_180_CALLEES: &[usize] = &[0usize, 3usize, 156usize, 19usize, 153usize, 1usize, 154usize, 155usize, 156usize, 0usize, 19usize, 17usize, 151usize, 144usize, 2usize, 52usize, 1usize];
const FN_181_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 19usize, 153usize, 156usize, 3usize, 157usize, 158usize, 155usize, 1usize, 0usize, 158usize];
const FN_182_CALLEES: &[usize] = &[0usize, 59usize, 54usize, 156usize];
const FN_183_CALLEES: &[usize] = &[0usize, 65usize, 54usize, 156usize];
const FN_184_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 19usize, 56usize, 59usize, 60usize, 158usize];
const FN_185_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 54usize, 3usize, 59usize, 158usize];
const FN_186_GLOBALS: &[usize] = &[8usize];
const FN_186_CALLEES: &[usize] = &[0usize, 142usize, 54usize, 55usize, 156usize, 13usize, 3usize, 12usize, 8usize, 144usize, 1usize, 20usize, 2usize, 17usize, 158usize];
const FN_187_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_188_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_189_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 54usize, 3usize, 6usize, 4usize, 19usize, 156usize, 144usize, 152usize, 2usize, 158usize];
const FN_190_CALLEES: &[usize] = &[0usize, 59usize];
const FN_191_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 1usize];
const FN_192_CALLEES: &[usize] = &[0usize, 20usize, 68usize, 0usize];
const FN_193_CALLEES: &[usize] = &[0usize, 3usize, 156usize, 20usize, 59usize, 1usize];
const FN_194_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 156usize, 7usize, 1usize, 158usize, 9usize, 2usize];
const FN_195_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 156usize, 20usize, 59usize, 13usize, 158usize, 3usize];
const FN_196_CALLEES: &[usize] = &[0usize, 1usize, 156usize, 20usize, 59usize, 60usize, 61usize, 7usize, 158usize, 143usize, 160usize, 2usize];
const FN_197_GLOBALS: &[usize] = &[8usize];
const FN_197_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 156usize, 19usize, 0usize, 17usize];
const FN_198_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 156usize, 1usize, 5usize, 69usize, 7usize, 158usize, 143usize, 160usize, 152usize, 156usize, 2usize];
const FN_199_CALLEES: &[usize] = &[0usize, 19usize, 153usize, 154usize, 155usize, 156usize];
const FN_200_CALLEES: &[usize] = &[0usize, 156usize, 6usize, 159usize, 160usize, 7usize, 19usize, 5usize, 0usize, 158usize];
const FN_201_CALLEES: &[usize] = &[0usize, 53usize];
const FN_202_CALLEES: &[usize] = &[0usize, 20usize, 156usize, 3usize];
const FN_203_CALLEES: &[usize] = &[0usize, 7usize, 156usize];
const FN_204_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 20usize, 3usize, 1usize, 158usize, 2usize, 7usize, 161usize];
const FN_205_CALLEES: &[usize] = &[0usize, 156usize, 2usize, 0usize, 1usize, 13usize, 4usize, 20usize, 158usize];
const FN_206_CALLEES: &[usize] = &[0usize, 52usize];
const FN_207_CALLEES: &[usize] = &[0usize, 157usize, 158usize, 154usize];
const FN_208_GLOBALS: &[usize] = &[207usize, 213usize, 48usize, 51usize, 54usize, 56usize, 61usize, 62usize, 64usize, 65usize, 377usize, 75usize, 77usize, 81usize, 96usize, 97usize, 103usize, 104usize, 122usize, 123usize, 125usize, 144usize, 145usize, 170usize, 176usize, 198usize, 268usize];
const FN_208_CALLEES: &[usize] = &[0usize, 59usize];
const FN_209_CALLEES: &[usize] = &[0usize];
const FN_210_GLOBALS: &[usize] = &[144usize, 146usize, 170usize, 206usize];
const FN_210_CALLEES: &[usize] = &[0usize, 59usize];
const FN_211_GLOBALS: &[usize] = &[284usize, 318usize, 349usize, 354usize, 363usize];
const FN_211_CALLEES: &[usize] = &[0usize, 59usize];
const FN_212_GLOBALS: &[usize] = &[250usize, 267usize, 280usize, 283usize, 321usize, 344usize, 356usize, 362usize, 366usize, 371usize, 55usize, 60usize, 200usize, 51usize];
const FN_212_CALLEES: &[usize] = &[0usize, 59usize];
const FN_213_CALLEES: &[usize] = &[0usize];
const FN_214_GLOBALS: &[usize] = &[382usize, 383usize, 384usize];
const FN_214_CALLEES: &[usize] = &[0usize, 4usize, 5usize, 3usize];
const FN_215_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 77usize, 2usize, 3usize, 79usize, 108usize, 158usize];
const FN_216_CALLEES: &[usize] = &[0usize, 160usize, 156usize];
const FN_217_CALLEES: &[usize] = &[0usize, 156usize, 149usize];
const FN_218_GLOBALS: &[usize] = &[34usize, 30usize, 31usize];
const FN_218_CALLEES: &[usize] = &[0usize, 59usize];
const FN_219_GLOBALS: &[usize] = &[36usize];
const FN_219_CALLEES: &[usize] = &[0usize, 2usize, 156usize, 1usize, 20usize, 59usize];
const FN_220_GLOBALS: &[usize] = &[47usize, 35usize];
const FN_220_CALLEES: &[usize] = &[0usize, 20usize, 59usize, 1usize, 1usize, 8usize];
const FN_221_GLOBALS: &[usize] = &[47usize, 5usize, 35usize, 36usize];
const FN_221_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 59usize, 1usize, 156usize, 3usize, 2usize, 7usize, 4usize, 158usize];
const FN_222_GLOBALS: &[usize] = &[47usize, 35usize, 36usize];
const FN_222_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 59usize, 1usize, 3usize, 2usize, 7usize, 4usize, 158usize];
const FN_223_GLOBALS: &[usize] = &[47usize, 35usize];
const FN_223_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 59usize, 1usize, 7usize, 3usize, 8usize, 156usize, 158usize];
const FN_224_CALLEES: &[usize] = &[0usize, 20usize, 1usize, 13usize, 4usize, 158usize];
const FN_225_CALLEES: &[usize] = &[0usize, 83usize, 13usize, 2usize, 1usize, 3usize, 158usize, 1usize, 7usize, 163usize, 156usize];
const FN_226_CALLEES: &[usize] = &[0usize, 104usize];
const FN_227_CALLEES: &[usize] = &[0usize];
const FN_228_GLOBALS: &[usize] = &[5usize];
const FN_228_CALLEES: &[usize] = &[0usize, 63usize, 161usize, 64usize, 156usize, 81usize];
const FN_229_CALLEES: &[usize] = &[0usize, 161usize];
const FN_230_GLOBALS: &[usize] = &[36usize, 47usize, 35usize, 34usize];
const FN_230_CALLEES: &[usize] = &[0usize, 156usize, 1usize, 20usize, 59usize, 1usize, 80usize, 0usize, 0usize, 2usize];
const FN_231_CALLEES: &[usize] = &[0usize, 71usize, 156usize, 3usize, 3usize, 7usize];
const FN_232_CALLEES: &[usize] = &[0usize, 71usize, 156usize, 3usize];
const FN_233_CALLEES: &[usize] = &[0usize, 87usize, 156usize];
const FN_234_CALLEES: &[usize] = &[0usize, 87usize, 156usize];
const FN_235_CALLEES: &[usize] = &[0usize, 87usize, 156usize];
const FN_236_CALLEES: &[usize] = &[0usize, 87usize, 156usize];
const FN_237_CALLEES: &[usize] = &[0usize, 42usize, 72usize, 156usize];
const FN_238_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 72usize];
const FN_239_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 13usize, 72usize];
const FN_240_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 6usize, 72usize];
const FN_241_CALLEES: &[usize] = &[0usize, 156usize, 7usize, 71usize, 2usize, 4usize, 7usize, 15usize, 13usize];
const FN_242_CALLEES: &[usize] = &[0usize, 156usize, 7usize, 71usize, 5usize, 3usize, 7usize, 3usize, 0usize, 8usize];
const FN_243_CALLEES: &[usize] = &[0usize, 13usize, 20usize, 156usize, 3usize, 158usize];
const FN_244_CALLEES: &[usize] = &[0usize, 156usize, 142usize, 72usize, 13usize, 4usize, 28usize, 6usize, 3usize, 27usize, 158usize, 97usize];
const FN_245_CALLEES: &[usize] = &[0usize, 156usize, 72usize, 13usize, 0usize, 3usize, 158usize, 97usize];
const FN_246_CALLEES: &[usize] = &[0usize, 7usize, 156usize, 71usize, 142usize, 9usize, 4usize, 3usize];
const FN_247_CALLEES: &[usize] = &[0usize, 84usize, 100usize];
const FN_248_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 98usize, 164usize, 82usize];
const FN_249_CALLEES: &[usize] = &[0usize, 7usize, 156usize, 71usize, 142usize, 9usize, 4usize, 13usize, 72usize, 10usize, 0usize];
const FN_250_CALLEES: &[usize] = &[0usize, 84usize, 103usize];
const FN_251_CALLEES: &[usize] = &[0usize, 87usize, 156usize, 99usize, 164usize, 0usize, 98usize, 82usize];
const FN_252_CALLEES: &[usize] = &[0usize, 156usize];
const FN_253_CALLEES: &[usize] = &[0usize];
const FN_254_CALLEES: &[usize] = &[0usize];
const FN_255_CALLEES: &[usize] = &[0usize, 63usize];
const FN_256_CALLEES: &[usize] = &[0usize, 64usize, 156usize];
const FN_257_CALLEES: &[usize] = &[0usize, 156usize, 110usize];
const FN_258_CALLEES: &[usize] = &[0usize, 156usize, 104usize];
const FN_259_CALLEES: &[usize] = &[0usize, 156usize, 7usize, 5usize, 20usize, 1usize, 158usize];
const FN_260_CALLEES: &[usize] = &[0usize, 20usize, 156usize];
const FN_261_CALLEES: &[usize] = &[0usize, 19usize, 156usize];
const FN_262_CALLEES: &[usize] = &[0usize, 13usize, 94usize, 3usize, 158usize];
const FN_263_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 162usize];
const FN_264_CALLEES: &[usize] = &[0usize, 1usize, 155usize];
const FN_265_CALLEES: &[usize] = &[0usize, 142usize];
const FN_266_CALLEES: &[usize] = &[0usize, 113usize, 13usize, 4usize, 3usize, 158usize];
const FN_267_CALLEES: &[usize] = &[0usize, 162usize];
const FN_268_CALLEES: &[usize] = &[0usize, 112usize];
const FN_269_GLOBALS: &[usize] = &[386usize, 387usize];
const FN_269_CALLEES: &[usize] = &[0usize, 5usize, 3usize];
const FN_270_CALLEES: &[usize] = &[0usize, 156usize, 142usize, 7usize, 4usize, 28usize, 4usize, 2usize, 27usize, 158usize, 1usize];
const FN_271_CALLEES: &[usize] = &[0usize, 71usize, 156usize, 5usize, 7usize, 2usize, 116usize, 5usize, 158usize, 7usize];
const FN_272_CALLEES: &[usize] = &[0usize, 71usize, 0usize];
const FN_273_CALLEES: &[usize] = &[0usize, 0usize];
const FN_274_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 3usize, 158usize];
const FN_275_CALLEES: &[usize] = &[0usize, 4usize, 20usize, 156usize, 113usize];
const FN_276_CALLEES: &[usize] = &[0usize, 4usize, 20usize, 156usize, 113usize, 13usize, 4usize, 3usize, 158usize, 1usize];
const FN_277_CALLEES: &[usize] = &[0usize, 116usize, 13usize, 4usize, 3usize, 158usize];
const FN_278_GLOBALS: &[usize] = &[24usize];
const FN_278_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 115usize];
const FN_279_GLOBALS: &[usize] = &[386usize, 387usize];
const FN_279_CALLEES: &[usize] = &[0usize, 71usize, 5usize, 3usize];
const FN_280_CALLEES: &[usize] = &[0usize, 1usize, 157usize, 158usize, 154usize];
const FN_281_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 156usize, 4usize, 4usize, 2usize, 158usize];
const FN_282_GLOBALS: &[usize] = &[115usize, 47usize, 116usize];
const FN_282_CALLEES: &[usize] = &[0usize, 114usize, 13usize, 3usize, 162usize, 158usize];
const FN_283_CALLEES: &[usize] = &[0usize, 156usize, 122usize];
const FN_284_GLOBALS: &[usize] = &[115usize];
const FN_284_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 162usize];
const FN_285_GLOBALS: &[usize] = &[41usize, 42usize];
const FN_285_CALLEES: &[usize] = &[0usize, 59usize];
const FN_286_GLOBALS: &[usize] = &[44usize, 45usize];
const FN_286_CALLEES: &[usize] = &[0usize, 59usize];
const FN_287_GLOBALS: &[usize] = &[41usize, 42usize, 44usize, 45usize, 47usize, 268usize];
const FN_287_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_288_CALLEES: &[usize] = &[0usize, 2usize, 7usize, 156usize];
const FN_289_CALLEES: &[usize] = &[0usize, 7usize, 71usize, 156usize, 4usize, 4usize, 2usize, 158usize, 1usize, 154usize, 6usize, 112usize, 105usize];
const FN_290_GLOBALS: &[usize] = &[51usize, 53usize, 55usize, 52usize, 268usize, 47usize];
const FN_290_CALLEES: &[usize] = &[0usize, 156usize, 159usize, 122usize, 0usize, 162usize, 4usize, 13usize, 3usize, 158usize];
const FN_291_GLOBALS: &[usize] = &[51usize, 47usize, 52usize];
const FN_291_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_292_GLOBALS: &[usize] = &[24usize, 389usize];
const FN_292_CALLEES: &[usize] = &[0usize, 59usize, 61usize, 71usize, 5usize];
const FN_293_GLOBALS: &[usize] = &[51usize, 53usize, 65usize, 47usize, 52usize];
const FN_293_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_294_CALLEES: &[usize] = &[0usize, 3usize, 73usize];
const FN_295_GLOBALS: &[usize] = &[24usize];
const FN_295_CALLEES: &[usize] = &[0usize, 59usize, 76usize];
const FN_296_GLOBALS: &[usize] = &[201usize, 47usize, 268usize, 35usize, 176usize];
const FN_296_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 162usize, 159usize, 122usize, 71usize, 115usize];
const FN_297_GLOBALS: &[usize] = &[212usize];
const FN_297_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 131usize];
const FN_298_GLOBALS: &[usize] = &[221usize, 250usize, 232usize, 269usize, 246usize, 252usize, 253usize, 259usize, 228usize, 229usize];
const FN_298_CALLEES: &[usize] = &[0usize, 127usize, 156usize, 0usize, 59usize];
const FN_299_GLOBALS: &[usize] = &[24usize, 207usize, 213usize];
const FN_299_CALLEES: &[usize] = &[0usize, 59usize];
const FN_300_GLOBALS: &[usize] = &[24usize, 51usize, 58usize, 47usize, 268usize, 35usize, 36usize, 41usize, 42usize, 44usize, 45usize];
const FN_300_CALLEES: &[usize] = &[0usize, 59usize, 0usize, 156usize, 0usize, 2usize, 162usize];
const FN_301_CALLEES: &[usize] = &[0usize, 3usize, 74usize];
const FN_302_GLOBALS: &[usize] = &[212usize, 122usize, 123usize, 213usize];
const FN_302_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_303_GLOBALS: &[usize] = &[24usize];
const FN_303_CALLEES: &[usize] = &[0usize, 59usize, 75usize];
const FN_304_GLOBALS: &[usize] = &[47usize, 268usize, 41usize, 42usize, 44usize, 45usize, 35usize, 36usize, 58usize, 59usize, 51usize, 52usize, 24usize, 26usize];
const FN_304_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 2usize, 0usize, 106usize, 61usize, 107usize];
const FN_305_CALLEES: &[usize] = &[0usize, 6usize, 156usize, 165usize];
const FN_306_GLOBALS: &[usize] = &[41usize, 42usize, 43usize, 44usize, 45usize, 46usize, 47usize];
const FN_306_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_307_GLOBALS: &[usize] = &[58usize, 47usize, 59usize];
const FN_307_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_308_GLOBALS: &[usize] = &[55usize];
const FN_308_CALLEES: &[usize] = &[0usize, 4usize, 162usize, 7usize, 71usize, 156usize, 4usize, 2usize, 4usize, 2usize, 158usize];
const FN_309_GLOBALS: &[usize] = &[47usize, 35usize, 36usize];
const FN_309_CALLEES: &[usize] = &[0usize, 13usize, 59usize, 3usize, 158usize];
const FN_310_GLOBALS: &[usize] = &[58usize, 53usize, 47usize, 54usize, 24usize, 59usize, 268usize];
const FN_310_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 122usize, 159usize, 61usize, 13usize, 3usize, 158usize];
const FN_311_GLOBALS: &[usize] = &[47usize, 268usize];
const FN_311_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_312_GLOBALS: &[usize] = &[385usize];
const FN_312_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 3usize, 158usize];
const FN_313_GLOBALS: &[usize] = &[35usize, 47usize, 176usize, 268usize, 160usize];
const FN_313_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 162usize, 3usize, 158usize];
const FN_314_GLOBALS: &[usize] = &[47usize, 268usize];
const FN_314_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 162usize];
const FN_315_CALLEES: &[usize] = &[0usize, 20usize, 156usize, 111usize];
const FN_316_CALLEES: &[usize] = &[0usize, 20usize, 156usize, 13usize, 4usize, 3usize, 158usize, 1usize];
const FN_317_CALLEES: &[usize] = &[0usize, 137usize, 3usize, 2usize, 156usize, 63usize, 86usize, 165usize, 122usize, 64usize, 124usize, 0usize];
const FN_318_GLOBALS: &[usize] = &[217usize, 201usize, 160usize, 81usize];
const FN_318_CALLEES: &[usize] = &[0usize, 156usize, 120usize, 0usize, 162usize, 122usize, 71usize];
const FN_319_GLOBALS: &[usize] = &[217usize, 177usize, 35usize, 47usize, 176usize, 160usize, 178usize, 81usize, 55usize];
const FN_319_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 72usize, 162usize, 158usize, 120usize, 156usize, 0usize, 4usize, 122usize];
const FN_320_GLOBALS: &[usize] = &[24usize, 47usize, 268usize, 176usize, 200usize, 41usize, 42usize, 44usize, 45usize, 58usize, 51usize, 53usize, 65usize, 75usize];
const FN_320_CALLEES: &[usize] = &[0usize, 119usize, 156usize, 13usize, 0usize, 59usize, 3usize, 118usize, 0usize, 154usize, 4usize, 3usize, 7usize, 4usize, 1usize, 158usize];
const FN_321_CALLEES: &[usize] = &[0usize, 121usize, 155usize, 156usize, 2usize];
const FN_322_GLOBALS: &[usize] = &[217usize, 177usize, 160usize, 178usize, 75usize, 76usize, 77usize];
const FN_322_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 3usize, 4usize, 158usize, 120usize, 0usize, 162usize, 159usize, 122usize, 71usize];
const FN_323_GLOBALS: &[usize] = &[217usize, 160usize, 75usize, 76usize, 177usize, 178usize, 77usize];
const FN_323_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 156usize, 1usize, 4usize, 158usize, 120usize, 0usize, 162usize, 122usize, 71usize, 159usize, 14usize];
const FN_324_GLOBALS: &[usize] = &[206usize];
const FN_324_CALLEES: &[usize] = &[0usize, 72usize, 156usize, 0usize];
const FN_325_CALLEES: &[usize] = &[0usize, 0usize, 156usize];
const FN_326_GLOBALS: &[usize] = &[144usize, 170usize];
const FN_326_CALLEES: &[usize] = &[0usize, 0usize, 156usize, 13usize, 72usize, 3usize, 158usize];
const FN_327_GLOBALS: &[usize] = &[146usize, 175usize];
const FN_327_CALLEES: &[usize] = &[0usize, 115usize, 121usize, 154usize, 156usize, 0usize, 162usize, 72usize, 0usize, 0usize];
const FN_328_CALLEES: &[usize] = &[0usize, 162usize, 156usize, 71usize, 13usize, 3usize, 21usize, 72usize, 2usize, 113usize, 114usize, 3usize, 2usize];
const FN_329_GLOBALS: &[usize] = &[385usize];
const FN_329_CALLEES: &[usize] = &[0usize, 13usize, 71usize, 3usize, 156usize, 21usize, 72usize, 2usize, 113usize, 114usize, 3usize, 2usize];
const FN_330_GLOBALS: &[usize] = &[171usize, 131usize, 174usize, 269usize];
const FN_330_CALLEES: &[usize] = &[0usize, 156usize, 3usize, 124usize, 71usize, 115usize, 121usize, 154usize, 140usize, 2usize, 135usize, 127usize, 0usize, 59usize];
const FN_331_GLOBALS: &[usize] = &[171usize, 131usize, 174usize];
const FN_331_CALLEES: &[usize] = &[0usize, 71usize, 113usize, 156usize, 114usize, 3usize, 124usize, 115usize, 15usize, 154usize];
const FN_332_CALLEES: &[usize] = &[0usize, 156usize, 6usize];
const FN_333_GLOBALS: &[usize] = &[212usize, 213usize];
const FN_333_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 7usize];
const FN_334_GLOBALS: &[usize] = &[47usize, 268usize, 35usize, 26usize, 58usize, 59usize, 24usize, 212usize, 51usize, 213usize, 52usize, 391usize, 386usize];
const FN_334_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 0usize, 59usize, 3usize, 73usize, 71usize, 0usize, 154usize, 4usize, 61usize, 74usize, 115usize, 1usize, 5usize, 2usize, 158usize];
const FN_335_CALLEES: &[usize] = &[0usize, 147usize, 156usize, 0usize];
const FN_336_CALLEES: &[usize] = &[0usize, 10usize, 149usize];
const FN_337_GLOBALS: &[usize] = &[47usize, 268usize, 35usize, 36usize, 26usize, 27usize, 58usize, 59usize, 24usize, 391usize, 386usize];
const FN_337_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize, 73usize, 61usize, 74usize, 71usize, 115usize, 5usize, 2usize];
const FN_338_GLOBALS: &[usize] = &[217usize, 177usize, 35usize, 47usize, 176usize, 160usize, 178usize];
const FN_338_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 72usize, 162usize, 158usize, 137usize, 63usize, 86usize, 156usize, 165usize, 122usize, 6usize, 64usize, 159usize, 70usize];
const FN_339_CALLEES: &[usize] = &[0usize, 155usize, 156usize, 64usize, 122usize];
const FN_340_CALLEES: &[usize] = &[0usize, 130usize, 149usize];
const FN_341_CALLEES: &[usize] = &[0usize, 9usize, 149usize];
const FN_342_CALLEES: &[usize] = &[0usize, 86usize, 156usize, 165usize, 122usize, 6usize, 64usize, 159usize, 70usize];
const FN_343_CALLEES: &[usize] = &[0usize, 156usize, 64usize, 122usize];
const FN_344_GLOBALS: &[usize] = &[55usize, 216usize, 201usize, 35usize, 47usize, 176usize, 268usize];
const FN_344_CALLEES: &[usize] = &[0usize, 102usize, 63usize, 156usize, 72usize, 13usize, 3usize, 162usize, 158usize, 7usize, 5usize, 130usize];
const FN_345_CALLEES: &[usize] = &[0usize, 138usize, 127usize, 156usize, 63usize, 9usize];
const FN_346_GLOBALS: &[usize] = &[170usize];
const FN_346_CALLEES: &[usize] = &[0usize, 72usize, 156usize, 0usize, 71usize, 115usize, 122usize, 154usize, 144usize, 120usize];
const FN_347_GLOBALS: &[usize] = &[134usize];
const FN_347_CALLEES: &[usize] = &[0usize, 3usize, 156usize, 71usize, 115usize, 122usize, 154usize, 144usize, 120usize];
const FN_348_GLOBALS: &[usize] = &[132usize];
const FN_348_CALLEES: &[usize] = &[0usize, 72usize, 3usize, 156usize, 71usize, 115usize, 122usize, 154usize, 121usize, 112usize];
const FN_349_GLOBALS: &[usize] = &[146usize];
const FN_349_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 71usize, 115usize, 11usize];
const FN_350_GLOBALS: &[usize] = &[47usize, 268usize, 24usize, 51usize, 52usize];
const FN_350_CALLEES: &[usize] = &[0usize, 119usize, 156usize, 13usize, 0usize, 59usize, 3usize, 118usize, 71usize, 113usize, 2usize, 154usize, 11usize, 4usize, 158usize];
const FN_351_GLOBALS: &[usize] = &[268usize, 47usize, 24usize, 53usize];
const FN_351_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 0usize, 59usize, 3usize, 61usize, 158usize];
const FN_352_GLOBALS: &[usize] = &[144usize, 153usize, 170usize, 187usize, 198usize, 205usize, 206usize, 221usize, 250usize, 232usize, 269usize, 235usize, 246usize, 252usize, 253usize, 259usize, 228usize, 229usize];
const FN_352_CALLEES: &[usize] = &[0usize, 71usize, 113usize, 156usize, 121usize, 155usize, 0usize, 59usize, 134usize, 129usize, 142usize, 143usize, 114usize, 13usize, 154usize, 14usize];
const FN_353_GLOBALS: &[usize] = &[47usize];
const FN_353_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_354_GLOBALS: &[usize] = &[47usize, 53usize, 54usize];
const FN_354_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_355_GLOBALS: &[usize] = &[24usize, 53usize];
const FN_355_CALLEES: &[usize] = &[0usize, 0usize, 156usize, 0usize, 61usize, 59usize, 0usize];
const FN_356_CALLEES: &[usize] = &[0usize, 0usize, 156usize, 0usize];
const FN_357_GLOBALS: &[usize] = &[176usize];
const FN_357_CALLEES: &[usize] = &[0usize, 71usize, 113usize, 59usize, 75usize, 156usize, 121usize, 155usize, 129usize, 142usize, 143usize, 130usize, 114usize, 2usize];
const FN_358_GLOBALS: &[usize] = &[145usize];
const FN_358_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 0usize, 71usize, 142usize, 3usize, 158usize];
const FN_359_GLOBALS: &[usize] = &[171usize];
const FN_359_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 156usize, 124usize, 71usize, 115usize, 122usize, 154usize, 0usize, 142usize, 3usize, 158usize];
const FN_360_GLOBALS: &[usize] = &[170usize, 144usize, 171usize];
const FN_360_CALLEES: &[usize] = &[0usize, 13usize, 156usize, 123usize, 115usize, 114usize, 72usize, 0usize, 71usize, 122usize, 154usize, 0usize, 162usize, 124usize, 142usize, 3usize, 158usize];
const FN_361_GLOBALS: &[usize] = &[51usize];
const FN_361_CALLEES: &[usize] = &[0usize, 128usize, 154usize, 156usize, 155usize, 141usize, 64usize, 122usize, 138usize, 2usize, 135usize, 134usize, 136usize, 0usize, 162usize, 6usize];
const FN_362_CALLEES: &[usize] = &[0usize, 113usize, 156usize, 122usize, 126usize, 148usize, 155usize, 114usize, 15usize, 0usize];
const FN_363_GLOBALS: &[usize] = &[146usize, 175usize];
const FN_363_CALLEES: &[usize] = &[0usize, 113usize, 156usize, 122usize, 121usize, 154usize, 155usize, 0usize, 59usize, 114usize, 159usize, 126usize, 148usize, 2usize, 15usize, 0usize];
const FN_364_GLOBALS: &[usize] = &[355usize, 49usize, 50usize, 144usize, 153usize, 170usize, 187usize, 198usize, 205usize, 206usize];
const FN_364_CALLEES: &[usize] = &[0usize, 2usize, 156usize, 122usize, 0usize, 4usize, 159usize, 162usize, 118usize, 71usize, 122usize, 154usize, 129usize, 11usize, 121usize, 59usize, 134usize, 119usize, 2usize];
const FN_365_GLOBALS: &[usize] = &[201usize];
const FN_365_CALLEES: &[usize] = &[0usize, 127usize, 156usize, 159usize, 122usize, 0usize, 162usize, 71usize, 2usize, 4usize, 13usize, 3usize, 7usize, 4usize, 158usize, 12usize, 138usize];
const FN_366_GLOBALS: &[usize] = &[383usize, 384usize];
const FN_366_CALLEES: &[usize] = &[0usize, 156usize, 3usize, 5usize, 142usize, 0usize];
const FN_367_CALLEES: &[usize] = &[0usize, 1usize, 154usize];
const FN_368_GLOBALS: &[usize] = &[134usize];
const FN_368_CALLEES: &[usize] = &[0usize, 72usize, 3usize, 156usize, 71usize, 115usize, 122usize, 154usize, 144usize, 151usize];
const FN_369_GLOBALS: &[usize] = &[382usize, 146usize, 143usize, 168usize];
const FN_369_CALLEES: &[usize] = &[0usize, 71usize, 3usize, 156usize, 5usize, 150usize, 0usize, 115usize, 1usize, 135usize];
const FN_370_GLOBALS: &[usize] = &[216usize, 201usize, 35usize, 47usize, 176usize, 268usize];
const FN_370_CALLEES: &[usize] = &[0usize, 72usize, 13usize, 3usize, 162usize, 4usize, 158usize];
const FN_371_CALLEES: &[usize] = &[0usize, 115usize, 156usize, 159usize, 122usize, 146usize, 20usize, 4usize, 142usize];
const FN_372_CALLEES: &[usize] = &[0usize, 156usize];
const FN_373_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 3usize, 1usize, 158usize];
const FN_374_CALLEES: &[usize] = &[0usize, 0usize, 20usize, 156usize, 142usize];
const FN_375_CALLEES: &[usize] = &[0usize, 0usize, 20usize, 156usize, 142usize, 13usize, 4usize, 3usize, 158usize, 1usize];
const FN_376_GLOBALS: &[usize] = &[212usize, 221usize, 250usize, 232usize, 269usize, 235usize, 144usize, 153usize, 170usize, 198usize, 206usize, 51usize, 65usize];
const FN_376_CALLEES: &[usize] = &[0usize, 156usize, 0usize, 59usize];
const FN_377_GLOBALS: &[usize] = &[372usize, 373usize, 39usize, 40usize];
const FN_377_CALLEES: &[usize] = &[0usize, 156usize, 4usize, 12usize];
const FN_378_CALLEES: &[usize] = &[0usize, 72usize, 3usize, 156usize, 124usize, 71usize, 115usize, 1usize, 0usize, 154usize];
const FN_379_GLOBALS: &[usize] = &[382usize, 383usize, 384usize, 171usize, 129usize, 172usize, 173usize, 376usize];
const FN_379_CALLEES: &[usize] = &[0usize, 71usize, 3usize, 5usize, 156usize, 140usize, 125usize, 77usize, 2usize, 72usize, 4usize, 0usize, 113usize, 141usize];
const FN_380_GLOBALS: &[usize] = &[201usize, 382usize, 47usize, 268usize, 115usize, 116usize];
const FN_380_CALLEES: &[usize] = &[0usize, 2usize, 2usize, 156usize, 0usize, 162usize, 71usize, 4usize, 4usize, 13usize, 3usize, 7usize, 4usize, 158usize, 12usize, 59usize, 0usize, 114usize, 154usize, 12usize];
const FN_381_CALLEES: &[usize] = &[0usize, 122usize, 156usize, 155usize, 152usize, 13usize, 0usize, 154usize, 4usize, 158usize];
const FN_382_CALLEES: &[usize] = &[0usize, 108usize, 153usize, 107usize];
const FN_383_CALLEES: &[usize] = &[0usize, 110usize, 154usize, 109usize, 156usize];
const FN_384_CALLEES: &[usize] = &[156usize];
const FN_406_CALLEES: &[usize] = &[156usize];
const FN_407_CALLEES: &[usize] = &[156usize];
const FN_410_CALLEES: &[usize] = &[156usize];
const FN_413_CALLEES: &[usize] = &[148usize];
const FN_415_CALLEES: &[usize] = &[156usize];
const FN_418_CALLEES: &[usize] = &[156usize];
const FN_427_CALLEES: &[usize] = &[156usize];
const FN_428_CALLEES: &[usize] = &[156usize];
const FN_431_CALLEES: &[usize] = &[156usize];
const FN_433_CALLEES: &[usize] = &[156usize];
const FN_434_CALLEES: &[usize] = &[156usize];
const FN_436_CALLEES: &[usize] = &[156usize];
const FN_437_CALLEES: &[usize] = &[156usize];
const FN_438_CALLEES: &[usize] = &[162usize];
const FN_440_CALLEES: &[usize] = &[161usize];
const FN_441_CALLEES: &[usize] = &[156usize];
const FN_443_CALLEES: &[usize] = &[156usize];
const FN_447_CALLEES: &[usize] = &[0usize, 156usize, 155usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_6ba0432cd7cf, step: None, globals: FN_323_GLOBALS, callees: FN_323_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_dc61069ab2fe, step: None, globals: FN_352_GLOBALS, callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_5b29f72f59cd, step: Some(ctb_wasm_sub_85900_04292_1::ChunkFns::f_5b29f72f59cd_step), globals: FN_357_GLOBALS, callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_44293698fb63, step: None, globals: FN_360_GLOBALS, callees: FN_360_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_d517268cb3f2, step: None, globals: &[], callees: FN_378_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_991075b9937e, step: None, globals: &[], callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_612c7c601260, step: Some(ctb_wasm_sub_85900_04292_1::ChunkFns::f_612c7c601260_step), globals: FN_327_GLOBALS, callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_f22b62fd6d8e, step: None, globals: FN_358_GLOBALS, callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_b646317657ab, step: None, globals: FN_359_GLOBALS, callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_0ac5780a4512, step: None, globals: &[], callees: FN_375_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_dcfb91efad95, step: None, globals: &[], callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_4df58cab0814, step: Some(ctb_wasm_sub_85900_04292_1::ChunkFns::f_4df58cab0814_step), globals: FN_363_GLOBALS, callees: FN_363_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da2266d64bd1, step: None, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_bdfdb379f4f0, step: None, globals: FN_313_GLOBALS, callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_c905f2ea34aa, step: None, globals: FN_320_GLOBALS, callees: FN_320_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_b92acb3dceb9, step: None, globals: FN_326_GLOBALS, callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0f40f7ed4a49, step: None, globals: &[], callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_449026915b15, step: None, globals: FN_330_GLOBALS, callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_85ed755433d7, step: None, globals: FN_331_GLOBALS, callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_a71492e901e5_step), globals: &[], callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_e5a38c894280, step: Some(ctb_wasm_sub_85900_04292_1::ChunkFns::f_e5a38c894280_step), globals: FN_344_GLOBALS, callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_3da758d6a373, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_3da758d6a373_step), globals: &[], callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_c0902ba29c11, step: None, globals: FN_348_GLOBALS, callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_c9b21b4e896d, step: None, globals: FN_349_GLOBALS, callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_4dc1fa60cdf9, step: None, globals: FN_350_GLOBALS, callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_e382a9ca6fc8, step: None, globals: FN_351_GLOBALS, callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_18e17033d154, step: None, globals: FN_361_GLOBALS, callees: FN_361_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_22ef41a91b2a, step: None, globals: FN_334_GLOBALS, callees: FN_334_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_30d1c4968c09, step: None, globals: FN_379_GLOBALS, callees: FN_379_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_5c635410bddb, step: None, globals: &[], callees: FN_381_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a7e73fa05f05, step: None, globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5c06f1814f81, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8ba6a77ef47c, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94_step), globals: FN_87_GLOBALS, callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5b9a8ea9dc49, step: None, globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_90_GLOBALS, callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_91_GLOBALS, callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4f67b78c75ce, step: None, globals: FN_92_GLOBALS, callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_59e94571c701, step: None, globals: FN_93_GLOBALS, callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7b2c35be9d49, step: None, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_74a9fa2bfe0a, step: None, globals: FN_99_GLOBALS, callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4fbf59feb15f, step: None, globals: FN_100_GLOBALS, callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd26bdb27e07, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2e4d9f5b106a, step: None, globals: FN_116_GLOBALS, callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705_step), globals: &[], callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_98dff3b8d075, step: None, globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6d4f85b73052, step: None, globals: &[], callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b877ff870bd7, step: None, globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c98619de64a4, step: None, globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_194959f8417c, step: None, globals: &[], callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_932fef2939d1, step: None, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_09800fe9ca29, step: None, globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5_step), globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67_step), globals: &[], callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b_step), globals: FN_147_GLOBALS, callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388_step), globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f_step), globals: &[], callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3d62550f8c7b, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_7b2673a6e437, step: None, globals: &[], callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_177e46f9a897, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9aaed9dd0ad1, step: None, globals: FN_153_GLOBALS, callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8f8506d6df3c, step: None, globals: &[], callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50_step), globals: &[], callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4d14c603695c, step: None, globals: &[], callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a_step), globals: &[], callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d1b11ed3f241, step: None, globals: &[], callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_8950e55cf334, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_04b5dc12a38b, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2e367e131bdc, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_6bee46ec6726, step: None, globals: FN_212_GLOBALS, callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_aec8a7332769, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_12070b02595d, step: None, globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_2ffc4f64548a, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_fdd54a07dc94, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_cd08df52955e, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b10680a1330d, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_d9a21be549c4, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_d9a21be549c4_step), globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_9f4c4c0374ea, step: None, globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_10b9df16690c, step: None, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_6bc112fd1abb, step: None, globals: &[], callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_0d972a01a64d, step: None, globals: FN_319_GLOBALS, callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b52072b004d7, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_b52072b004d7_step), globals: &[], callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_348f4f239ee8, step: None, globals: FN_322_GLOBALS, callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_3b8f06cfe4fe, step: None, globals: FN_324_GLOBALS, callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5ce2792a1f1f, step: None, globals: FN_329_GLOBALS, callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_c16f79ef7d64, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_c16f79ef7d64_step), globals: &[], callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_8::ChunkFns::f_d3f25ae6c9ba, step: Some(ctb_wasm_sub_85899_92792_8::ChunkFns::f_d3f25ae6c9ba_step), globals: &[], callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_b322c7d3ae59, step: None, globals: FN_338_GLOBALS, callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_08eeae167496, step: Some(ctb_wasm_sub_85899_99792_5::ChunkFns::f_08eeae167496_step), globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_332ff1f852b1, step: None, globals: &[], callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_774cb8cfe141, step: None, globals: FN_346_GLOBALS, callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_d2ff3bad6aab, step: None, globals: FN_347_GLOBALS, callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_fb1ad65b2f5b, step: None, globals: FN_364_GLOBALS, callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_aff5cf9b4f39, step: None, globals: FN_365_GLOBALS, callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_2a08715399ac, step: None, globals: FN_368_GLOBALS, callees: FN_368_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_ba1f6b22d37a, step: None, globals: FN_369_GLOBALS, callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_479644712411, step: None, globals: FN_370_GLOBALS, callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_991400c9c88c, step: None, globals: &[], callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_9817a965a0ec, step: None, globals: &[], callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_63ba69e7ea54, step: None, globals: &[], callees: FN_374_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_2cc3c6b43465, step: None, globals: FN_377_GLOBALS, callees: FN_377_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_413_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6b201c7793d9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0135d9aa351d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_05275c674cef, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_17e7d6020573, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ea9d9ce995ad, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d173a6c779a9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_21fc3127218b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_364f639db195, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_434_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_438_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_440_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_443_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3703e1ea6014, step: None, globals: &[], callees: FN_42_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_069bfa53719d, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_410_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_418_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_428_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_431_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_436_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_7c382c975385, step: None, globals: &[], callees: FN_316_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_589e8eed1433, step: Some(ctb_wasm_sub_85900_04292::ChunkFns::f_589e8eed1433_step), globals: FN_300_GLOBALS, callees: FN_300_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_bf8c929a0c0b, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_9213231b1a98, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_55ae44798bb7, step: None, globals: &[], callees: FN_315_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_00d25e39b88f, step: None, globals: FN_311_GLOBALS, callees: FN_311_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_76cbde9a8b23, step: None, globals: FN_353_GLOBALS, callees: FN_353_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_ece00e361bb4, step: None, globals: FN_354_GLOBALS, callees: FN_354_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_23dba6d7dd06, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_f681612d625d, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_18::ChunkFns::f_a7d19e3810df, step: None, globals: FN_230_GLOBALS, callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_6cc2b20c847e, step: None, globals: FN_355_GLOBALS, callees: FN_355_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ca2f44c9c36d, step: None, globals: &[], callees: FN_356_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_406_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_433_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_437_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b7aa7a0cf1a, step: None, globals: &[], callees: FN_199_CALLEES },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8d2498732f32, step: None, globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a_step), globals: &[], callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_6b0b72a523bd, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_e9d910f2850b, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_af70e6f6b98e, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2bd2a6484e4c, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f05c740771f1, step: None, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_686b6e76d75b, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_18::ChunkFns::f_4479fda59898, step: None, globals: FN_219_GLOBALS, callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_779cd80c722b, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6a5b733dfe02, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_2e5391ad1289, step: None, globals: FN_290_GLOBALS, callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_f45c77f4909a, step: None, globals: FN_296_GLOBALS, callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_2a2b0cd219a0, step: None, globals: FN_310_GLOBALS, callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_499785e7ae25, step: None, globals: FN_314_GLOBALS, callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_8508f495a593, step: None, globals: FN_333_GLOBALS, callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_415_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_051d0f6d698c, step: None, globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_dac8c097eb6b, step: None, globals: FN_287_GLOBALS, callees: FN_287_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_91724bba92b0, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8784b6b05afe, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3de003086be6, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ad3879a41b90, step: None, globals: FN_68_GLOBALS, callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ba147d615bd8, step: None, globals: FN_69_GLOBALS, callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_70_GLOBALS, callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_71_GLOBALS, callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_72_GLOBALS, callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074_step), globals: FN_82_GLOBALS, callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8_step), globals: FN_83_GLOBALS, callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5d1809e7ac76, step: None, globals: FN_84_GLOBALS, callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5065397f1541, step: None, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3739361f4d86, step: None, globals: &[], callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8450c6613461, step: None, globals: &[], callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d665406e3926, step: None, globals: &[], callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bb49ba0df57a, step: None, globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8_step), globals: &[], callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab_step), globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64_step), globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e8d866d5258f, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_425cd097561c, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7_step), globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1_step), globals: FN_130_GLOBALS, callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_131_GLOBALS, callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_132_GLOBALS, callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c36970612d37, step: None, globals: FN_142_GLOBALS, callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0ad35ae415c3, step: None, globals: &[], callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e35c60480e6f, step: None, globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311_step), globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0f10e0a30bb9, step: None, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae102363b7e9, step: None, globals: FN_173_GLOBALS, callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_57f7b3f30fad, step: None, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_917f968a4d01, step: None, globals: FN_175_GLOBALS, callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_afc9c260653b, step: None, globals: &[], callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ecbcd2f7b6b1, step: None, globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f951fcb23ee0, step: None, globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_fb3aea01b1b3, step: None, globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4c16c9740699, step: None, globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_01311bf54532, step: None, globals: &[], callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_75975c09d77c, step: None, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_353248f84b3c, step: None, globals: FN_197_GLOBALS, callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_97575159cb9b, step: None, globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_c1d1e315a1d9, step: None, globals: FN_208_GLOBALS, callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_015f9073be43, step: None, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_ff8cce07e6e3, step: None, globals: FN_210_GLOBALS, callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_92defd2c8a24, step: None, globals: FN_211_GLOBALS, callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_2c4dd4deba78, step: None, globals: FN_214_GLOBALS, callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_a633aa78ba0f, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5c11e72c9404, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_18::ChunkFns::f_02c14a525d55, step: None, globals: FN_218_GLOBALS, callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_18::ChunkFns::f_2346723b447d, step: None, globals: FN_221_GLOBALS, callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_18::ChunkFns::f_30baa171d09b, step: None, globals: FN_222_GLOBALS, callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_18::ChunkFns::f_57f81e354adb, step: None, globals: FN_223_GLOBALS, callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4c7e2ea3afe7, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_4c7e2ea3afe7_step), globals: FN_228_GLOBALS, callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_6::ChunkFns::f_c675129cb49a, step: None, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2cbd5487bc41, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_d80fdede095e, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_d80fdede095e_step), globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_277cb44041a6, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_946613f73e82, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_b9ce76c70f81, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_78b7f76e460f, step: None, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_14486b61afd1, step: None, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_624323577f60, step: None, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_69a671db8554, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0183d77b7d63, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0183d77b7d63_step), globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6d0e7c9d7845, step: None, globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0a9a4785c60a, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0a9a4785c60a_step), globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ef8b50543f8d, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_ef8b50543f8d_step), globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5d83dd576e51, step: None, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_674b7c311096, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_674b7c311096_step), globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_39e42491238e, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_32eeb58b33eb, step: Some(ctb_wasm_sub_85899_92792_7::ChunkFns::f_32eeb58b33eb_step), globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_ff549a208b37, step: None, globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_47accd0da995, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4907ab3a3b02, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_4907ab3a3b02_step), globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4907ab3a3b02, step: Some(ctb_wasm_sub_85899_99792_6::ChunkFns::f_4907ab3a3b02_step), globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6475fa024a46, step: None, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_13380c453510, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_68399f191b75, step: None, globals: FN_269_GLOBALS, callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_b929a22c04da, step: None, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_82f74da807e0, step: Some(ctb_wasm_sub_85899_92792_9::ChunkFns::f_82f74da807e0_step), globals: &[], callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_39a5a4c96503, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_39a5a4c96503_step), globals: FN_278_GLOBALS, callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_b79fbdbb0255, step: None, globals: FN_279_GLOBALS, callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_aad5346ca32a, step: None, globals: &[], callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_c5cf3b94cb66, step: None, globals: &[], callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_e5b26d426dbc, step: None, globals: FN_282_GLOBALS, callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_13f1e942dbfa, step: None, globals: &[], callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_0896555f96e7, step: None, globals: FN_284_GLOBALS, callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_d48593e491cb, step: None, globals: FN_285_GLOBALS, callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_d48593e491cb, step: None, globals: FN_286_GLOBALS, callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_4f7eecfe58d8, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_ebe895c80e09, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_955d96cdd7c8, step: None, globals: FN_291_GLOBALS, callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_7::ChunkFns::f_98d4f7574afc, step: None, globals: FN_292_GLOBALS, callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_e229e76db7ae, step: None, globals: FN_293_GLOBALS, callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d_step), globals: &[], callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db_step), globals: FN_295_GLOBALS, callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_ec47cfe5c291, step: Some(ctb_wasm_sub_85900_04292::ChunkFns::f_ec47cfe5c291_step), globals: FN_297_GLOBALS, callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_d1715351e030, step: None, globals: FN_298_GLOBALS, callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_35e5a0863ba9, step: None, globals: FN_299_GLOBALS, callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2254dd2e2d_step), globals: &[], callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_0b4bb018ead0, step: None, globals: FN_302_GLOBALS, callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c824ccff6db_step), globals: FN_303_GLOBALS, callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_be1ad7e373d1, step: None, globals: FN_304_GLOBALS, callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_766c7cced40b, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_5366ab87db95, step: None, globals: FN_306_GLOBALS, callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_51fd3caf619d, step: None, globals: FN_307_GLOBALS, callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_b082e27d0deb, step: None, globals: FN_308_GLOBALS, callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_d281692b140c, step: None, globals: FN_309_GLOBALS, callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_c322004ea546, step: None, globals: FN_318_GLOBALS, callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_597424b3b38b, step: None, globals: FN_337_GLOBALS, callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_41a17872f38f, step: None, globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_da4d734404c1, step: None, globals: &[], callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_b1fe8061a79c, step: None, globals: FN_366_GLOBALS, callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_a22b85ae0512, step: None, globals: &[], callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_df9d62c189a7, step: None, globals: FN_376_GLOBALS, callees: FN_376_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_1ed7bf238785, step: None, globals: FN_380_GLOBALS, callees: FN_380_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_76a9d0cc32a1, step: Some(ctb_wasm_sub_85900_04292::ChunkFns::f_76a9d0cc32a1_step), globals: &[], callees: FN_382_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_774b4930254a, step: Some(ctb_wasm_sub_85899_92792_10::ChunkFns::f_774b4930254a_step), globals: &[], callees: FN_383_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_441_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_18::ChunkFns::f_8eedf44d32e7, step: None, globals: FN_220_GLOBALS, callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_11::ChunkFns::f_56e04e8bb4be, step: None, globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_10::ChunkFns::f_2db8e1ab4828, step: None, globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_165_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e02f22d19586, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_edef68562519, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1cb2594471c2, step: None, globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7_step), globals: &[], callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9_step), globals: &[], callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_384_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_407_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_427_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_9::ChunkFns::f_ddef7396f086, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_ef50be3052ea, step: None, globals: FN_312_GLOBALS, callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_8d196c50ff40, step: None, globals: &[], callees: FN_373_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_447_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85900_04292_1::ChunkFns::f_c269d41b34c7, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i64_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I64_RET_I32,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i64_ret_i32: BOUND_SIG_P_I32_I32_I64_RET_I32,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i64_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_RET_I64,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I64_I32_RET_I64,
    sig_p_i32_i64_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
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
    (2228243u128, [0xf6, 0xcb, 0xcb, 0x33, 0xe0, 0xae, 0x27, 0x8f, 0xb8, 0x47, 0x78, 0x25, 0x7d, 0x67, 0x68, 0xa6, 0xe6, 0xfb, 0xaf, 0xb1, 0xe2, 0x9c, 0x8a, 0xee, 0x6c, 0x25, 0x6f, 0x36, 0x94, 0xec, 0x37, 0x93]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85900_04292/f19@l8590035235",
    accounting_version: 2u32,
    wasm_sha256: [0x08, 0xbc, 0xb0, 0x8f, 0x61, 0x34, 0xbc, 0xba, 0x3f, 0x17, 0x84, 0xb3, 0x34, 0x9c, 0xd1, 0x23, 0x67, 0xc4, 0xaa, 0x6d, 0x80, 0x0d, 0x99, 0x6d, 0x61, 0x90, 0xc2, 0x0d, 0xfd, 0xe5, 0xa3, 0x3c],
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
    let g380: i32 = 0i32;
    let g381: i32 = 0i32;
    let g382: i32 = 0i32;
    let g383: i32 = 0i32;
    let g384: i32 = 0i32;
    let g385: i32 = 0i32;
    let g386: i32 = 0i32;
    let g387: i32 = 0i32;
    let g388: i32 = 0i32;
    let g389: i32 = 0i32;
    let g390: i32 = 0i32;
    let g391: i32 = 0i32;
    let g392: i32 = 0i32;
    let g393: i32 = 0i32;
    let g394: i32 = 256i32;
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
    vm.heap_ptr = g394;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24, g25, g26, g27, g28, g29, g30, g31, g32, g33, g34, g35, g36, g37, g38, g39, g40, g41, g42, g43, g44, g45, g46, g47, g48, g49, g50, g51, g52, g53, g54, g55, g56, g57, g58, g59, g60, g61, g62, g63, g64, g65, g66, g67, g68, g69, g70, g71, g72, g73, g74, g75, g76, g77, g78, g79, g80, g81, g82, g83, g84, g85, g86, g87, g88, g89, g90, g91, g92, g93, g94, g95, g96, g97, g98, g99, g100, g101, g102, g103, g104, g105, g106, g107, g108, g109, g110, g111, g112, g113, g114, g115, g116, g117, g118, g119, g120, g121, g122, g123, g124, g125, g126, g127, g128, g129, g130, g131, g132, g133, g134, g135, g136, g137, g138, g139, g140, g141, g142, g143, g144, g145, g146, g147, g148, g149, g150, g151, g152, g153, g154, g155, g156, g157, g158, g159, g160, g161, g162, g163, g164, g165, g166, g167, g168, g169, g170, g171, g172, g173, g174, g175, g176, g177, g178, g179, g180, g181, g182, g183, g184, g185, g186, g187, g188, g189, g190, g191, g192, g193, g194, g195, g196, g197, g198, g199, g200, g201, g202, g203, g204, g205, g206, g207, g208, g209, g210, g211, g212, g213, g214, g215, g216, g217, g218, g219, g220, g221, g222, g223, g224, g225, g226, g227, g228, g229, g230, g231, g232, g233, g234, g235, g236, g237, g238, g239, g240, g241, g242, g243, g244, g245, g246, g247, g248, g249, g250, g251, g252, g253, g254, g255, g256, g257, g258, g259, g260, g261, g262, g263, g264, g265, g266, g267, g268, g269, g270, g271, g272, g273, g274, g275, g276, g277, g278, g279, g280, g281, g282, g283, g284, g285, g286, g287, g288, g289, g290, g291, g292, g293, g294, g295, g296, g297, g298, g299, g300, g301, g302, g303, g304, g305, g306, g307, g308, g309, g310, g311, g312, g313, g314, g315, g316, g317, g318, g319, g320, g321, g322, g323, g324, g325, g326, g327, g328, g329, g330, g331, g332, g333, g334, g335, g336, g337, g338, g339, g340, g341, g342, g343, g344, g345, g346, g347, g348, g349, g350, g351, g352, g353, g354, g355, g356, g357, g358, g359, g360, g361, g362, g363, g364, g365, g366, g367, g368, g369, g370, g371, g372, g373, g374, g375, g376, g377, g378, g379, g380, g381, g382, g383, g384, g385, g386, g387, g388, g389, g390, g391, g392, g393];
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
            "__c_379" => self.vm.globals_i32.get(380usize).copied(),
            "__c_380" => self.vm.globals_i32.get(381usize).copied(),
            "__c_381" => self.vm.globals_i32.get(382usize).copied(),
            "__c_382" => self.vm.globals_i32.get(383usize).copied(),
            "__c_383" => self.vm.globals_i32.get(384usize).copied(),
            "__c_384" => self.vm.globals_i32.get(385usize).copied(),
            "__c_385" => self.vm.globals_i32.get(386usize).copied(),
            "__c_386" => self.vm.globals_i32.get(387usize).copied(),
            "__c_387" => self.vm.globals_i32.get(388usize).copied(),
            "__c_388" => self.vm.globals_i32.get(389usize).copied(),
            "__c_389" => self.vm.globals_i32.get(390usize).copied(),
            "__c_390" => self.vm.globals_i32.get(391usize).copied(),
            "__c_391" => self.vm.globals_i32.get(392usize).copied(),
            "__c_392" => self.vm.globals_i32.get(393usize).copied(),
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

